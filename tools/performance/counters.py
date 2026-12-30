"""Instrumentation installed only in separately built operation-count binaries."""


def install(src, replace):
    world = src / "world.rs"
    for path in [world, src / "world/initialization.rs"]:
        lines = path.read_text().splitlines(keepends=True)
        for n, line in enumerate(lines):
            if line.strip() == "#[cfg(test)]" and any(
                marker in "".join(lines[n+1:n+4])
                for marker in ("WorldCloneCount", "WORLD_CLONES")
            ):
                lines[n] = ""
        path.write_text("".join(lines))
    with world.open("a") as f:
        f.write("""
thread_local! {
    static PERF: std::cell::Cell<[u64;4]> = const {std::cell::Cell::new([0;4])};
}
fn record(i:usize, amount:u64) {
    PERF.with(|cell| {
        let mut v=cell.get();
        v[i]+=amount;
        cell.set(v);
    });
}
""")
    path = src / "world/scripts.rs"
    replace(path, "#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]\npub struct ScriptState",
            "#[derive(Debug, PartialEq, Eq, save_derive::Save)]\npub struct ScriptState")
    with path.open("a") as f:
        f.write("""
impl Clone for ScriptState {
    fn clone(&self) -> Self {
        super::record(0, std::mem::size_of::<Self>() as u64);
        Self { vm:self.vm.clone(), delay:self.delay }
    }
}
""")
    path = src / "world/map.rs"
    replace(path, "        &mut Arc::make_mut(&mut self.cells)[c.index()]",
            """        if Arc::strong_count(&self.cells)>1 { super::record(1,1); }
        &mut Arc::make_mut(&mut self.cells)[c.index()]""")
    replace(path, "        let contacts = std::mem::take(&mut self.pending_contacts);",
            """        super::record(2,u64::from(self.pending_contacts.is_empty()));
        let contacts = std::mem::take(&mut self.pending_contacts);""")
    path = src / "world/skirmish.rs"
    if "pub sight: Box<[u8; 4096]>" in path.read_text():
        replace(path, "pub sight: Box<[u8; 4096]>", "pub sight: Sight")
        replace(path, "sight: Box::new([0; 4096]),", "sight: Sight(Box::new([0; 4096])),")
        with path.open("a") as f:
            f.write("""
#[derive(Debug)]
pub(super) struct Sight(Box<[u8;4096]>);
impl Clone for Sight {
    fn clone(&self)->Self { super::record(3,1); Self(self.0.clone()) }
}
impl std::ops::Deref for Sight {
    type Target=[u8;4096];
    fn deref(&self)->&Self::Target { &self.0 }
}
impl std::ops::DerefMut for Sight {
    fn deref_mut(&mut self)->&mut Self::Target { &mut self.0 }
}
""")
    elif "struct Sight(Arc<[u8; 4096]>)" in path.read_text():
        replace(path, "        Arc::make_mut(&mut self.0)",
                """        if Arc::strong_count(&self.0)>1 { super::record(3,1); }
        Arc::make_mut(&mut self.0)""")
    else:
        raise ValueError("Unrecognized multiplayer sight storage")
