//! Browse local recordings without loading every battle into memory.
use super::*;
use net::replay::Summary;
#[cfg(not(target_arch = "wasm32"))]
use std::io::Read;

/// Metadata for one selectable OBSR file.
struct Row {
    /// Save time in milliseconds since the Unix epoch.
    stamp: u64,
    /// Header summary, absent for unsupported files.
    summary: Option<Summary>,
    /// Native path for deferred loading.
    #[cfg(not(target_arch = "wasm32"))]
    path: std::path::PathBuf,
}

/// Inspect saved recording headers.
/// Returns the native replay list.
#[cfg(not(target_arch = "wasm32"))]
fn rows() -> Vec<Row> {
    let Some(dir) = openburseg::native_storage::data_directory() else {
        return vec![];
    };
    let Ok(files) = std::fs::read_dir(dir.join("replays")) else {
        return vec![];
    };
    files
        .flatten()
        .filter_map(|f| {
            let path = f.path();
            if !f.file_type().ok()?.is_file() || path.extension()? != "obsr" {
                return None;
            }
            let stamp = path
                .file_stem()?
                .to_str()
                .and_then(|s| s.parse().ok())
                .or_else(|| {
                    Some(
                        f.metadata()
                            .ok()?
                            .modified()
                            .ok()?
                            .duration_since(std::time::UNIX_EPOCH)
                            .ok()?
                            .as_millis() as u64,
                    )
                })
                .unwrap_or_default();
            let mut header = [0; 128];
            let summary = std::fs::File::open(&path)
                .and_then(|mut file| file.read_exact(&mut header))
                .ok()
                .and_then(|_| Replay::summary(&header).ok());
            Some(Row {
                stamp,
                summary,
                path,
            })
        })
        .collect()
}

/// Browser recording library bridge.
#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    #[link(wasm_import_module = "env")]
    #[allow(unsafe_code, reason = "Browser replay storage ABI")]
    unsafe extern "C" {
        pub(super) safe fn obs_library_list();
        safe fn obs_library_count() -> i32;
        /// Read a header into WASM.
        /// - `index` Row in the current query.
        /// - `dst` Writable 128-byte output.
        /// Returns the recording timestamp.
        fn obs_library_row(index: i32, dst: *mut u8) -> f64;
        pub(super) safe fn obs_library_open(stamp: f64);
    }
    /// Poll the current library query.
    /// Returns rows once the browser has loaded their headers.
    #[allow(unsafe_code, reason = "Fixed size synchronous header copy")]
    pub(super) fn rows() -> Option<Vec<Row>> {
        let n = obs_library_count();
        if n < 0 {
            return None;
        }
        Some(
            (0..n)
                .map(|i| {
                    let mut header = [0; 128];
                    // SAFETY: the bridge writes exactly 128 bytes and retains no pointer.
                    let stamp = unsafe { obs_library_row(i, header.as_mut_ptr()) } as u64;
                    Row {
                        stamp,
                        summary: Replay::summary(&header).ok(),
                    }
                })
                .collect(),
        )
    }
}

impl Row {
    /// Validate and index the selected recording.
    /// Returns a playable replay, cancellation or an error.
    async fn load(&self) -> net::Result<Option<Replay>> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Replay::from_file(&self.path).map(Some)
        }
        #[cfg(target_arch = "wasm32")]
        {
            web::obs_library_open(self.stamp as f64);
            playback::select().await
        }
    }
}

/// Paged recording picker for the multiplayer menu.
pub(super) struct Library {
    /// Header rows in descending save order.
    items: Vec<Row>,
    /// Zero-based page number.
    page: usize,
    /// Whether the current IndexedDB query is outstanding.
    #[cfg(target_arch = "wasm32")]
    loading: bool,
}

impl Library {
    /// Start loading library metadata.
    /// Returns the initial picker.
    pub(super) fn new() -> Self {
        #[cfg(target_arch = "wasm32")]
        web::obs_library_list();
        #[cfg(not(target_arch = "wasm32"))]
        let items = rows();
        #[cfg(target_arch = "wasm32")]
        let items = Vec::new();
        let mut list = Self {
            items,
            page: 0,
            #[cfg(target_arch = "wasm32")]
            loading: true,
        };
        list.items.sort_by_key(|r| std::cmp::Reverse(r.stamp));
        list
    }

    /// Display a page and process selection.
    /// - `ui` Menu input and drawing surface.
    /// Returns the load result on selection, otherwise no action.
    pub(super) async fn draw(&mut self, ui: &Ui<'_>) -> Option<net::Result<Option<Replay>>> {
        #[cfg(target_arch = "wasm32")]
        {
            if ui.button(210., 536., 156., "Open file") {
                playback::pick();
                return Some(playback::select().await);
            }
            if self.loading {
                let Some(items) = web::rows() else {
                    ui.text(58., 230., 19., "Loading...", PALE);
                    return None;
                };
                self.items = items;
                self.items.sort_by_key(|r| std::cmp::Reverse(r.stamp));
                self.loading = false;
            }
        }
        /// Rows per page.
        const N: usize = 7;
        for (x, title) in [(70., "HOUSES"), (518., "SAVED"), (775., "DURATION")] {
            ui.text(x, 197., 16., title, GOLD);
        }
        if self.items.is_empty() {
            ui.text(70., 245., 19., "No saved replays", PALE);
        }
        for (i, row) in self.items.iter().skip(self.page * N).take(N).enumerate() {
            let y = 211. + i as f32 * 39.;
            let clicked = ui.button(58., y, 844., "");
            let ink = if Rect::new(58., y, 844., 32.).contains(ui.mouse) {
                BG
            } else {
                PALE
            };
            if let Some(s) = &row.summary {
                let names = s
                    .houses
                    .iter()
                    .map(|&h| HOUSES[h as usize])
                    .collect::<Vec<_>>()
                    .join("  /  ");
                ui.text(70., y + 22., 18., &names, ink);
                ui.text(
                    775.,
                    y + 22.,
                    18.,
                    &crate::multiplayer_input::ReplayClock::label(s.seconds),
                    ink,
                );
            } else {
                ui.text(70., y + 22., 18., "Unsupported recording", ink);
            }
            ui.text(
                518.,
                y + 22.,
                18.,
                &crate::host::saves::local_time(row.stamp).to_string(),
                ink,
            );
            if clicked {
                return Some(row.load().await);
            }
        }
        let pages = self.items.len().div_ceil(N);
        if pages > 1 {
            ui.text(
                628.,
                558.,
                18.,
                &format!("{} / {}", self.page + 1, pages),
                PALE,
            );
            if self.page > 0 && ui.button(462., 536., 136., "Newer") {
                self.page -= 1
            }
            if self.page + 1 < pages && ui.button(746., 536., 156., "Older") {
                self.page += 1
            }
        }
        None
    }
}
