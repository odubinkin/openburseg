#!/usr/bin/env python3
"""Serialize local Cargo work and maintain only the dedicated disposable cache.

A soft allocated-size budget and an actively monitored filesystem reserve are
separate constraints. Never delete artifacts while a guarded process is alive.
All local compiling Cargo invocations must cooperate with this wrapper.
"""
from __future__ import annotations

import contextlib
import errno
import fcntl
import json
import os
from pathlib import Path
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time
from dataclasses import dataclass

ROOT = Path(__file__).resolve().parents[1]
GIB = 1024 ** 3
MARKER = ".dune2-cargo-cache-v1"
MARKER_CONTENT = b"Disposable Dune II Cargo artifacts\n"
COMMANDS = {"build", "check", "test", "clippy", "run", "bench", "doc", "fmt", "metadata"}
EXIT_TEMPFAIL = 75


@dataclass(frozen=True)
class Policy:
    max_bytes: int = 8 * GIB
    reserve_bytes: int = 20 * GIB
    stale_seconds: int = 7 * 24 * 60 * 60
    poll_seconds: float = 0.5
    terminate_seconds: float = 5.0


class GuardError(RuntimeError):
    pass


class Interrupted(Exception):
    pass


def note(message):
    print(f"[cargo-guard] {message}", file=sys.stderr, flush=True)


def format_bytes(n):
    return f"{n / GIB:.2f} GiB"


def exists(path):
    return os.path.lexists(path)


def directory(path, *, create=False):
    if create:
        path.mkdir(exist_ok=True)
    if not stat.S_ISDIR(path.lstat().st_mode) or path.resolve() != path:
        raise GuardError(f"Refusing non-directory or linked path: {path}")


def regular_file(path):
    info = path.lstat()
    if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
        raise GuardError(f"Refusing linked or non-regular state file: {path}")


def allocated_bytes(root):
    """Count allocated filesystem blocks, deduplicating hard links.

    Do not follow symlinks. APFS clones may still be counted more than once;
    disk_usage, not this estimate, determines the free-space safety reserve.
    """
    if not exists(root):
        return 0
    directory(root)
    seen = set()
    total = 0
    pending = [root]
    while pending:
        current = pending.pop()
        with os.scandir(current) as entries:
            for entry in entries:
                info = entry.stat(follow_symlinks=False)
                if stat.S_ISDIR(info.st_mode):
                    pending.append(Path(entry.path))
                else:
                    if info.st_nlink > 1:
                        key = (info.st_dev, info.st_ino)
                        if key in seen:
                            continue
                        seen.add(key)
                    total += info.st_blocks * 512
    return total


def cargo_arguments(args):
    """Reject options that can redirect the workspace or compilation cache."""
    if not args or args[0] not in COMMANDS:
        raise GuardError("Use a supported Cargo command, --status, or --prune")
    options = args[1:]
    if "--" in options:
        options = options[:options.index("--")]
    for arg in options:
        name = arg.split("=", 1)[0]
        if name in {"--target-dir", "--manifest-path", "--config", "--build-dir", "--artifact-dir", "--out-dir"}:
            raise GuardError(f"{name} is not allowed by the repository cache guard")
        if arg.startswith("-Z"):
            raise GuardError("Unstable Cargo options are not supported by the cache guard")
    return options


def selected_profile(args):
    options = cargo_arguments(args)
    profile = "release" if args[0] == "bench" else "debug"
    targets = set()
    i = 0
    while i < len(options):
        option = options[i]
        if option == "--release" or option == "-r":
            profile = "release"
        elif option == "--profile" or option.startswith("--profile="):
            if "=" in option:
                value = option.split("=", 1)[1]
            elif i + 1 < len(options):
                i += 1
                value = options[i]
            else:
                raise GuardError("Missing --profile value")
            profile = {"dev": "debug", "test": "debug", "bench": "release"}.get(value, value)
        elif option == "--target" or option.startswith("--target="):
            if "=" in option:
                value = option.split("=", 1)[1]
            elif i + 1 < len(options):
                i += 1
                value = options[i]
            else:
                raise GuardError("Missing --target value")
            targets.add(Path(value).stem if value.endswith(".json") else value)
        i += 1
    return profile, targets


def group_alive(pid):
    try:
        os.killpg(pid, 0)
    except ProcessLookupError:
        return False
    return True


def signal_group(pid, sig):
    try:
        os.killpg(pid, sig)
    except ProcessLookupError:
        pass


def stop_group(process, policy):
    """Terminate the whole subprocess session, not just Cargo's leader."""
    signal_group(process.pid, signal.SIGTERM)
    deadline = time.monotonic() + policy.terminate_seconds
    while time.monotonic() < deadline:
        process.poll()
        if not group_alive(process.pid):
            break
        time.sleep(0.05)
    if group_alive(process.pid):
        signal_group(process.pid, signal.SIGKILL)
    try:
        process.wait(timeout=policy.terminate_seconds)
    except subprocess.TimeoutExpired as error:
        raise GuardError("Cargo did not terminate; refusing cache deletion") from error
    deadline = time.monotonic() + policy.terminate_seconds
    while group_alive(process.pid) and time.monotonic() < deadline:
        time.sleep(0.05)
    if group_alive(process.pid):
        raise GuardError("Cargo process group still exists; refusing cache deletion")


@contextlib.contextmanager
def termination_handler():
    previous = signal.getsignal(signal.SIGTERM)

    def terminate(_signum, _frame):
        raise Interrupted("termination requested")

    signal.signal(signal.SIGTERM, terminate)
    try:
        yield
    finally:
        signal.signal(signal.SIGTERM, previous)


class CargoGuard:
    def __init__(self, root=ROOT, policy=Policy()):
        self.root = Path(root).resolve()
        self.target = self.root / "target"
        self.cache = self.target / "cargo"
        self.state = self.target / ".cargo-guard"
        self.policy = policy
        if min(policy.max_bytes, policy.reserve_bytes, policy.stale_seconds) < 0:
            raise ValueError("negative cache policy")

    @contextlib.contextmanager
    def locked(self):
        directory(self.target, create=True)
        directory(self.state, create=True)
        lock = self.state / "lock"
        fd = os.open(lock, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW, 0o600)
        try:
            info = os.fstat(fd)
            if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
                raise GuardError("Unsafe guard lock file")
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except OSError as error:
                if error.errno in (errno.EACCES, errno.EAGAIN):
                    raise GuardError("Another guarded Cargo command is active; retry after it exits") from error
                raise
            yield fd
        finally:
            # An inherited descriptor keeps the lock if the wrapper dies.
            os.close(fd)

    def ensure_cache(self):
        directory(self.target)
        directory(self.cache, create=True)
        marker = self.cache / MARKER
        if not exists(marker):
            if any(self.cache.iterdir()):
                raise GuardError(f"Unmarked cache {self.cache}; refusing to adopt or delete it")
            with marker.open("xb") as f:
                f.write(MARKER_CONTENT)
        regular_file(marker)
        if marker.read_bytes() != MARKER_CONTENT:
            raise GuardError("Unrecognized cache marker; refusing deletion")

    def free_bytes(self):
        return shutil.disk_usage(self.target).free

    def ledger(self):
        path = self.state / "last-used.json"
        if not exists(path):
            return {}
        regular_file(path)
        try:
            data = json.loads(path.read_text())
            if not isinstance(data, dict) or not all(
                isinstance(k, str) and type(v) in (int, float) and v >= 0 for k, v in data.items()
            ):
                raise ValueError("invalid ledger")
        except (ValueError, OSError) as error:
            raise GuardError("Invalid profile-use ledger; refusing age-based deletion") from error
        return data

    def save_ledger(self, data):
        directory(self.state)
        fd, name = tempfile.mkstemp(prefix="last-used-", dir=self.state)
        try:
            with os.fdopen(fd, "w") as f:
                json.dump(data, f, sort_keys=True)
                f.write("\n")
            os.replace(name, self.state / "last-used.json")
        finally:
            if exists(name):
                os.unlink(name)

    def profiles(self):
        """Recognize generated Cargo profile directories at host/target depth."""
        result = {}
        for parent in [self.cache, *self.cache.iterdir()]:
            if parent.is_symlink() or not parent.is_dir():
                continue
            if parent != self.cache and any((parent / p).is_dir() for p in ("deps", ".fingerprint", "incremental")):
                continue
            for p in parent.iterdir():
                if p.is_symlink() or not p.is_dir():
                    continue
                if any((p / key).is_dir() for key in ("deps", ".fingerprint", "incremental")):
                    result[p.relative_to(self.cache).as_posix()] = p
        return result

    def record_use(self, args):
        # Cache hits can leave mtimes unchanged. Record use explicitly.
        # Cross-target host dependencies are also retained. With an implicit
        # configured target, refresh matching profiles conservatively.
        profile, targets = selected_profile(args)
        now = time.time()
        old = self.ledger()
        data = {}
        for key, p in self.profiles().items():
            parts = key.split("/")
            used = p.name == profile and (len(parts) == 1 or not targets or parts[0] in targets)
            data[key] = now if used else old.get(key, now)
        self.save_ledger(data)

    def purge(self, reason):
        self.ensure_cache()
        if not shutil.rmtree.avoids_symlink_attacks:
            raise GuardError("This Python cannot safely remove an artifact tree")
        note(f"Cleaning only {self.cache.relative_to(self.root)}: {reason}")
        shutil.rmtree(self.cache)
        self.ensure_cache()
        self.save_ledger({})

    def maintain(self, *, require_reserve):
        self.ensure_cache()
        # Check disk pressure before traversing the artifact tree.
        free = self.free_bytes()
        if free < self.policy.reserve_bytes:
            self.purge(f"free space {format_bytes(free)} below reserve")
        else:
            profiles = self.profiles()
            old = self.ledger()
            now = time.time()
            new = {}
            for key, path in profiles.items():
                last = old.get(key, now)
                if now - last >= self.policy.stale_seconds:
                    directory(path)
                    if not shutil.rmtree.avoids_symlink_attacks:
                        raise GuardError("This Python cannot safely remove an artifact tree")
                    note(f"Removing unused Cargo profile {key}")
                    shutil.rmtree(path)
                else:
                    new[key] = last
            self.save_ledger(new)
            size = allocated_bytes(self.cache)
            if size >= self.policy.max_bytes:
                self.purge(f"allocated size {format_bytes(size)} reached soft budget")
        free = self.free_bytes()
        if require_reserve and free < self.policy.reserve_bytes:
            raise GuardError(f"Only {format_bytes(free)} free after cleanup; require {format_bytes(self.policy.reserve_bytes)}")
        return free

    def env(self):
        env = os.environ.copy()
        env.update(CARGO_TARGET_DIR=str(self.cache), CARGO_INCREMENTAL="0", CARGO_BUILD_BUILD_DIR=str(self.cache))
        return env

    def status(self, *, prune=False):
        with self.locked():
            self.ensure_cache()
            if prune:
                self.maintain(require_reserve=True)
            print(f"Cargo cache: {self.cache}")
            print(f"Allocated: {format_bytes(allocated_bytes(self.cache))} / {format_bytes(self.policy.max_bytes)} soft budget")
            print(f"Free: {format_bytes(self.free_bytes())} / {format_bytes(self.policy.reserve_bytes)} minimum reserve")
            print(f"Unused profiles: evict after {self.policy.stale_seconds / 86400:g} days")

    def run(self, args, *, after_success=None, executable="cargo"):
        args = list(args)
        cargo_arguments(args)
        with self.locked() as fd, termination_handler():
            self.maintain(require_reserve=True)
            note(f"Starting cargo {args[0]}; {format_bytes(self.free_bytes())} free")
            env = self.env()
            process = subprocess.Popen([executable, *args], cwd=self.root, env=env,
                                       start_new_session=True, pass_fds=(fd,))
            aborted = False
            try:
                while True:
                    try:
                        code = process.wait(timeout=self.policy.poll_seconds)
                        break
                    except subprocess.TimeoutExpired:
                        if self.free_bytes() < self.policy.reserve_bytes:
                            note("Free-space reserve reached; terminating the Cargo process group")
                            stop_group(process, self.policy)
                            aborted = True
                            code = EXIT_TEMPFAIL
                            break
                if group_alive(process.pid):
                    stop_group(process, self.policy)
                    aborted = True
                    code = EXIT_TEMPFAIL
            except (KeyboardInterrupt, Interrupted):
                stop_group(process, self.policy)
                aborted = True
                code = 130
            except BaseException:
                stop_group(process, self.policy)
                raise
            # No compiler/test/runner in the process group remains. Output
            # consumers run *before* post-build eviction.
            if self.free_bytes() < self.policy.reserve_bytes:
                aborted = True
                code = EXIT_TEMPFAIL
            try:
                self.record_use(args)
                if code == 0 and not aborted and after_success is not None:
                    after_success(self.cache, env)
            finally:
                self.maintain(require_reserve=False)
            free = self.free_bytes()
            note(f"Finished; {format_bytes(free)} free")
            if free < self.policy.reserve_bytes:
                return EXIT_TEMPFAIL
            return code if code >= 0 else 128 - code


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    guard = CargoGuard()
    try:
        if args == ["--help"] or not args:
            print(__doc__)
            print("Usage: python3 tools/cargo_guard.py <cargo subcommand> [arguments]\n"
                  "       python3 tools/cargo_guard.py --status | --prune")
            return 0 if args else 2
        if args == ["--status"] or args == ["--prune"]:
            guard.status(prune=args == ["--prune"])
            return 0
        return guard.run(args)
    except (GuardError, OSError) as error:
        note(str(error))
        return EXIT_TEMPFAIL
    except (KeyboardInterrupt, Interrupted):
        return 130


if __name__ == "__main__":
    sys.exit(main())
