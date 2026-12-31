//! Local folder music library for 100% offline playback.
//!
//! Selected folder paths are saved in `<data_dir>/local-folders.json` so they persist
//! across launches. Track IDs are prefixed with `"local:"` so `downloads::open`,
//! `downloads::cover`, `downloads::duration`, and `images::FILE_COVER` seamlessly
//! serve audio and embedded artwork from disk without any network requests.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, RwLock};

use crate::model::{Link, Thumb, Track};
use crate::stream::Shared;

const PREFIX: &str = "local:";
const CONFIG_FILE: &str = "local-folders.json";

const AUDIO_EXTS: &[&str] = &[
    "mp3", "m4a", "flac", "wav", "ogg", "opus", "aac", "alac", "webm",
];

struct State {
    config_file: PathBuf,
    folders: Vec<PathBuf>,
    by_id: HashMap<String, PathBuf>,
    durations_ms: HashMap<String, u64>,
}

static STATE: LazyLock<RwLock<State>> = LazyLock::new(|| {
    RwLock::new(State {
        config_file: PathBuf::new(),
        folders: Vec::new(),
        by_id: HashMap::new(),
        durations_ms: HashMap::new(),
    })
});

pub fn is_local(id: &str) -> bool {
    id.starts_with(PREFIX)
}

pub fn init(data_dir: &Path) {
    let config_file = data_dir.join(CONFIG_FILE);
    let folders: Vec<PathBuf> = std::fs::read(&config_file)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    let mut st = STATE.write().unwrap_or_else(|e| e.into_inner());
    st.config_file = config_file;
    st.folders = folders;
}

pub fn folders() -> Vec<PathBuf> {
    STATE.read().unwrap_or_else(|e| e.into_inner()).folders.clone()
}

pub fn add_folder(dir: PathBuf) -> Vec<Track> {
    if !dir.is_dir() {
        return scan_all();
    }
    let snapshot = {
        let mut st = STATE.write().unwrap_or_else(|e| e.into_inner());
        let exists = st.folders.iter().any(|p| p == &dir);
        if !exists {
            st.folders.push(dir);
        }
        save_folders(&st);
        st.folders.clone()
    };
    scan_folders(&snapshot)
}

pub fn remove_folder(dir: &Path) -> Vec<Track> {
    let snapshot = {
        let mut st = STATE.write().unwrap_or_else(|e| e.into_inner());
        st.folders.retain(|p| p != dir);
        save_folders(&st);
        st.folders.clone()
    };
    scan_folders(&snapshot)
}

pub fn scan_all() -> Vec<Track> {
    let snapshot = folders();
    scan_folders(&snapshot)
}

pub fn path(id: &str) -> Option<PathBuf> {
    if !is_local(id) {
        return None;
    }
    let p = STATE.read().unwrap_or_else(|e| e.into_inner()).by_id.get(id).cloned()?;
    p.is_file().then_some(p)
}

pub fn duration_ms(id: &str) -> u64 {
    if !is_local(id) {
        return 0;
    }
    STATE
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .durations_ms
        .get(id)
        .copied()
        .unwrap_or(0)
}

pub fn duration(id: &str) -> Option<u32> {
    let ms = duration_ms(id);
    (ms > 0).then_some((ms / 1000) as u32)
}

pub fn cover(id: &str) -> Option<Vec<u8>> {
    let p = path(id)?;
    crate::downloads::read_local_meta(&p)?.cover
}

/// Optional sidecar `.lrc` lyrics sitting beside the local audio file.
pub fn lyrics(id: &str) -> Option<crate::lyrics::LyricsSet> {
    let p = path(id)?;
    let lrc_path = p.with_extension("lrc");
    let text = std::fs::read_to_string(&lrc_path).ok()?;
    let song_ms = duration_ms(id) as i32;
    let parsed = crate::lyrics::from_local_file(&text, song_ms)?;
    Some(crate::lyrics::LyricsSet {
        sources: vec![parsed],
        ..Default::default()
    })
}

pub fn open(id: &str) -> Option<Arc<Shared>> {
    let p = path(id)?;
    let data = std::fs::read(&p).ok()?;
    log::info!("{id}: playing local folder file {}", p.display());
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or_default();
    let known_ms = duration_ms(id);
    let info = crate::quality::StreamInfo::downloaded(ext, &data, known_ms);
    let shared = Shared::from_bytes(data, known_ms, None);
    shared.set_info(info);
    Some(shared)
}

fn save_folders(st: &State) {
    if st.config_file.as_os_str().is_empty() {
        return;
    }
    if let Ok(bytes) = serde_json::to_vec_pretty(&st.folders) {
        let _ = crate::cache::write_atomic(&st.config_file, &bytes);
    }
}

fn scan_folders(dirs: &[PathBuf]) -> Vec<Track> {
    let mut files = Vec::new();
    let mut seen_paths = HashSet::new();
    for dir in dirs {
        if dir.is_dir() {
            collect_audio_files(dir, &mut files, &mut seen_paths, 0);
        }
    }
    files.sort_by(|a, b| a.to_string_lossy().to_lowercase().cmp(&b.to_string_lossy().to_lowercase()));

    let mut by_id = HashMap::with_capacity(files.len());
    let mut durations_ms = HashMap::with_capacity(files.len());
    let mut tracks = Vec::with_capacity(files.len());

    for file in files {
        let id = track_id(&file);
        let (track, dur_ms) = build_track(&id, &file);
        by_id.insert(id.clone(), file);
        if dur_ms > 0 {
            durations_ms.insert(id, dur_ms);
        }
        tracks.push(track);
    }

    let mut st = STATE.write().unwrap_or_else(|e| e.into_inner());
    st.by_id = by_id;
    st.durations_ms = durations_ms;
    tracks
}

fn collect_audio_files(dir: &Path, out: &mut Vec<PathBuf>, seen: &mut HashSet<PathBuf>, depth: usize) {
    if depth > 8 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            subdirs.push(path);
        } else if is_audio_file(&path) && seen.insert(path.clone()) {
            out.push(path);
        }
    }
    for sub in subdirs {
        collect_audio_files(&sub, out, seen, depth + 1);
    }
}

fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| AUDIO_EXTS.iter().any(|ok| ok.eq_ignore_ascii_case(ext)))
}

fn track_id(path: &Path) -> String {
    // Deterministic FNV-1a 64-bit hash so track IDs stay stable across rescans.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in path.to_string_lossy().to_lowercase().as_bytes() {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{PREFIX}{hash:016x}")
}

fn probe_duration_ms(path: &Path) -> u64 {
    use lofty::config::ParseOptions;
    use lofty::file::AudioFile;
    let Ok(file) = std::fs::File::open(path) else {
        return 0;
    };
    let reader = std::io::BufReader::new(file);
    let options = ParseOptions::new().read_tags(false).read_cover_art(false);
    let Ok(probe) = lofty::probe::Probe::new(reader).options(options).guess_file_type() else {
        return 0;
    };
    let Ok(audio) = probe.read() else {
        return 0;
    };
    audio.properties().duration().as_millis() as u64
}

fn build_track(id: &str, path: &Path) -> (Track, u64) {
    let meta = crate::downloads::read_local_meta(path);
    let dur_ms = probe_duration_ms(path);
    let fallback_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Track")
        .to_owned();
    let fallback_artist = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or("Local Folder")
        .to_owned();

    let (title, artists, album, track_nr, explicit, has_cover) = match meta {
        Some(m) => {
            let t = m.title.filter(|s| !s.trim().is_empty()).unwrap_or(fallback_title);
            let a: Vec<Link> = if m.artists.is_empty() {
                vec![Link { name: fallback_artist, id: None }]
            } else {
                m.artists
                    .into_iter()
                    .filter(|s| !s.trim().is_empty())
                    .map(|name| Link { name, id: None })
                    .collect()
            };
            let alb = m.album.filter(|s| !s.trim().is_empty()).map(|name| Link { name, id: None });
            (t, a, alb, m.track_nr, m.explicit, m.cover.is_some())
        }
        None => (
            fallback_title,
            vec![Link { name: fallback_artist, id: None }],
            None,
            None,
            false,
            false,
        ),
    };

    let thumbs = if has_cover {
        vec![Thumb {
            url: format!("{}{id}", crate::images::FILE_COVER),
            width: 512,
            height: 512,
        }]
    } else {
        Vec::new()
    };

    let track = Track {
        id: id.to_owned(),
        title,
        artists,
        album,
        duration: (dur_ms > 0).then_some((dur_ms / 1000) as u32),
        thumbs,
        track_nr,
        plays: None,
        music_video: false,
        video: false,
        explicit,
        stands_for: None,
    };
    (track, dur_ms)
}
