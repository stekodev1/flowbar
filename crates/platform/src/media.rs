//! What is playing, from whichever app plays it.
use crate::image::{self, Pixels};
use crate::Post;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::*;
use windows::Storage::Streams::*;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, IsWindow, PostMessageW, WM_APPCOMMAND};

type Session = GlobalSystemMediaTransportControlsSession;
type Manager = GlobalSystemMediaTransportControlsSessionManager;

#[derive(Clone, Debug)]
pub struct Track {
    pub app: String,
    pub title: String,
    pub artist: String,
    pub cover: Option<Arc<Pixels>>,
    pub playing: bool,
    /// Seconds at the moment `at`.
    pub position: f64,
    pub duration: f64,
    pub at: Instant,
    pub can_next: bool,
    pub can_prev: bool,
    pub can_seek: bool,
    /// How many apps offer something to play.
    pub sources: usize,
}
impl Track {
    pub fn now(&self) -> f64 {
        let p = self.position + if self.playing { self.at.elapsed().as_secs_f64() } else { 0.0 };
        if self.duration > 0.0 {
            p.min(self.duration)
        } else {
            p
        }
    }
}
impl PartialEq for Track {
    fn eq(&self, o: &Self) -> bool {
        let same_cover = match (&self.cover, &o.cover) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        same_cover
            && (&self.app, &self.title, &self.artist, self.playing, self.duration, self.can_next, self.can_prev, self.can_seek, self.sources)
                == (&o.app, &o.title, &o.artist, o.playing, o.duration, o.can_next, o.can_prev, o.can_seek, o.sources)
            && (self.now() - o.now()).abs() < 1.5
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    /// Sessions came or went; look again.
    Sessions,
    /// Something about the current one changed.
    Changed,
    /// Title or cover changed.
    Song,
    Toggle,
    Next,
    Prev,
    Seek(f64),
    /// Follow the next app that has something to play.
    Other,
    Players,
    Preview(u64, Button),
    /// Lightweight local Spotify window poll (never touches WinRT SMTC).
    PollSpotify,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Previous,
    Play,
    Pause,
    Next,
}

/// Window previews need only the transport state, even for players that are not current.
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub key: u64,
    pub app: String,
    pub playing: bool,
    pub can_play_pause: bool,
    pub can_prev: bool,
    pub can_next: bool,
}

struct Transport {
    key: u64,
    app: String,
    session: Session,
    token: i64,
}
impl Transport {
    fn new(key: u64, session: Session, tx: &Sender<Cmd>) -> Result<Self> {
        let app = session.SourceAppUserModelId()?.to_string();
        let tx = tx.clone();
        let token = session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
            let _ = tx.send(Cmd::Players);
            Ok(())
        }))?;
        Ok(Self { key, app, session, token })
    }

    fn state(&self) -> Result<Player> {
        let info = self.session.GetPlaybackInfo()?;
        let c = info.Controls()?;
        let playing = info.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
        Ok(Player {
            key: self.key,
            app: self.app.clone(),
            playing,
            can_play_pause: c.IsPlayPauseToggleEnabled()? || if playing { c.IsPauseEnabled()? } else { c.IsPlayEnabled()? },
            can_prev: c.IsPreviousEnabled()?,
            can_next: c.IsNextEnabled()?,
        })
    }

    fn press(&self, button: Button) -> Result<()> {
        let s = &self.session;
        let info = s.GetPlaybackInfo()?;
        let c = info.Controls()?;
        let playing = info.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
        match button {
            Button::Previous if c.IsPreviousEnabled()? => {
                s.TrySkipPreviousAsync()?;
            }
            Button::Next if c.IsNextEnabled()? => {
                s.TrySkipNextAsync()?;
            }
            Button::Pause if playing && c.IsPauseEnabled()? => {
                s.TryPauseAsync()?;
            }
            Button::Play if !playing && c.IsPlayEnabled()? => {
                s.TryPlayAsync()?;
            }
            Button::Play | Button::Pause if playing == (button == Button::Pause) && c.IsPlayPauseToggleEnabled()? => {
                s.TryTogglePlayPauseAsync()?;
            }
            _ => {}
        }
        Ok(())
    }
}
impl Drop for Transport {
    fn drop(&mut self) {
        let _ = self.session.RemovePlaybackInfoChanged(self.token);
    }
}

const TICKS: f64 = 1e7;

fn cover(r: &IRandomAccessStreamReference) -> Option<Pixels> {
    let s = r.OpenReadAsync().ok()?.join().ok()?;
    let n = s.Size().ok()?;
    if n == 0 || n > 20_000_000 {
        return None;
    }
    let rd = DataReader::CreateDataReader(&s.GetInputStreamAt(0).ok()?).ok()?;
    rd.LoadAsync(n as u32).ok()?.join().ok()?;
    let mut b = vec![0u8; n as usize];
    rd.ReadBytes(&mut b).ok()?;
    image::decode(&b, 400).ok()
}

struct Watch {
    session: Session,
    tokens: [i64; 3],
}
impl Watch {
    fn new(session: Session, tx: &Sender<Cmd>) -> Result<Watch> {
        let send = |c: Cmd| {
            let tx = tx.clone();
            move || {
                let _ = tx.send(c);
                Ok(())
            }
        };
        let (a, b, c) = (send(Cmd::Song), send(Cmd::Changed), send(Cmd::Changed));
        let tokens = [
            session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| a()))?,
            session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| b()))?,
            session.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| c()))?,
        ];
        Ok(Watch { session, tokens })
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.session.RemoveMediaPropertiesChanged(self.tokens[0]);
        let _ = self.session.RemovePlaybackInfoChanged(self.tokens[1]);
        let _ = self.session.RemoveTimelinePropertiesChanged(self.tokens[2]);
    }
}

fn read(s: &Session, song: &(String, String, Option<Arc<Pixels>>), sources: usize) -> Result<Track> {
    let i = s.GetPlaybackInfo()?;
    let c = i.Controls()?;
    let t = s.GetTimelineProperties()?;
    let playing = i.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
    let end = t.EndTime()?.Duration as f64 / TICKS - t.StartTime()?.Duration as f64 / TICKS;
    // The position is as old as its timestamp says.
    let stamp = t.LastUpdatedTime()?.UniversalTime as f64 / TICKS - 11_644_473_600.0;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    let age = if playing && stamp > 1e9 { (now - stamp).clamp(0.0, 6.0 * 3600.0) } else { 0.0 };
    Ok(Track {
        app: s.SourceAppUserModelId()?.to_string(),
        title: song.0.clone(),
        artist: song.1.clone(),
        cover: song.2.clone(),
        playing,
        position: (t.Position()?.Duration as f64 / TICKS + age).max(0.0),
        duration: end.max(0.0),
        at: Instant::now(),
        can_next: c.IsNextEnabled()?,
        can_prev: c.IsPreviousEnabled()?,
        can_seek: c.IsPlaybackPositionEnabled()? && end > 0.0,
        sources,
    })
}

/// Direct Spotify Desktop fallback: works regardless of SMTC settings or VoiceMeeter audio routing.
/// Fast-paths a cached HWND via `IsWindow` + `GetWindowTextW` (~1us, zero `EnumWindows` / `OpenProcess`).
fn spotify_window(cached: Option<&(isize, String)>) -> Option<(isize, String, String)> {
    if let Some((h, exe)) = cached {
        let hwnd = HWND(*h as _);
        unsafe {
            if IsWindow(Some(hwnd)).as_bool() {
                let mut buf = [0u16; 256];
                let n = GetWindowTextW(hwnd, &mut buf);
                if n > 0 {
                    let title = String::from_utf16_lossy(&buf[..n as usize]);
                    if title.contains(" - ") || title.starts_with("Spotify") {
                        return Some((*h, exe.clone(), title));
                    }
                }
            }
        }
    }
    struct Found(Option<(isize, String, String)>);
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            let out = &mut *(l.0 as *mut Found);
            let mut cls = [0u16; 32];
            let cn = GetClassNameW(h, &mut cls);
            if cn <= 0 {
                return true.into();
            }
            // Spotify Desktop always uses Electron/Chromium top-level class `Chrome_WidgetWin_1`.
            // Filtering by class avoids `OpenProcess` on 95%+ of unrelated OS windows.
            const CHROME_CLS: [u16; 18] = [
                b'C' as u16, b'h' as u16, b'r' as u16, b'o' as u16, b'm' as u16, b'e' as u16,
                b'_' as u16, b'W' as u16, b'i' as u16, b'd' as u16, b'g' as u16, b'e' as u16,
                b't' as u16, b'W' as u16, b'i' as u16, b'n' as u16, b'_' as u16, b'1' as u16,
            ];
            if cls[..cn as usize] != CHROME_CLS {
                return true.into();
            }
            let mut buf = [0u16; 256];
            let n = GetWindowTextW(h, &mut buf);
            if n <= 0 {
                return true.into();
            }
            let title = String::from_utf16_lossy(&buf[..n as usize]);
            if !(title.contains(" - ") || title.starts_with("Spotify")) {
                return true.into();
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if let Some(path) = crate::util::process_path(pid) {
                if path.to_lowercase().ends_with("\\spotify.exe") {
                    out.0 = Some((h.0 as isize, path, title));
                    return false.into();
                }
            }
            true.into()
        }
    }
    let mut f = Found(None);
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut f as *mut _ as isize));
    }
    f.0
}

fn spotify_cmd(h: isize, cmd: Cmd) {
    const APPCOMMAND_MEDIA_NEXTTRACK: isize = 11 << 16;
    const APPCOMMAND_MEDIA_PREVIOUSTRACK: isize = 12 << 16;
    const APPCOMMAND_MEDIA_PLAY_PAUSE: isize = 14 << 16;
    let code = match cmd {
        Cmd::Toggle => APPCOMMAND_MEDIA_PLAY_PAUSE,
        Cmd::Next => APPCOMMAND_MEDIA_NEXTTRACK,
        Cmd::Prev => APPCOMMAND_MEDIA_PREVIOUSTRACK,
        _ => return,
    };
    unsafe {
        if IsWindow(Some(HWND(h as _))).as_bool() {
            let _ = PostMessageW(Some(HWND(h as _)), WM_APPCOMMAND, WPARAM(0), LPARAM(code));
        }
    }
}

pub fn start(post: Post<Option<Track>>, post_players: Post<Vec<Player>>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    let own = tx.clone();
    crate::util::thread("media", move || {
        let Ok(m) = Manager::RequestAsync().and_then(|a| a.join()) else { return };
        let send = own.clone();
        let _ = m.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
            let _ = send.send(Cmd::Sessions);
            Ok(())
        }));
        let send = own.clone();
        let _ = m.SessionsChanged(&TypedEventHandler::new(move |_, _| {
            let _ = send.send(Cmd::Sessions);
            Ok(())
        }));
        let mut watch: Option<Watch> = None;
        let mut picked: Option<String> = None;
        let mut song = (String::new(), String::new(), None);
        let mut smtc_cache: Option<Track> = None;
        let mut last: Option<Track> = None;
        let mut spotify_last: Option<(isize, String, String, String)> = None;
        let mut spotify_hwnd: Option<(isize, String)> = None;
        let mut last_sp_scan = Instant::now() - Duration::from_secs(10);
        let mut cmd = Cmd::Sessions;
        let mut transports: Vec<Transport> = Vec::new();
        let mut players = Vec::new();
        let mut sequence = 0;
        let mut all: Vec<Session> = vec![];
        loop {
            if cmd != Cmd::PollSpotify {
                if cmd == Cmd::Sessions {
                    // Let rapid SessionsChanged bursts (browser tab switches) settle before RPC calls.
                    std::thread::sleep(Duration::from_millis(40));
                    while let Ok(next_cmd) = rx.try_recv() {
                        if !matches!(next_cmd, Cmd::Sessions | Cmd::Players | Cmd::Changed) {
                            cmd = next_cmd;
                            break;
                        }
                    }
                    all = m.GetSessions().map(|v| v.into_iter().collect()).unwrap_or_default();
                    // Reuse existing Transport handlers for unchanged sessions to avoid WinRT RPC churn.
                    let mut old = std::mem::take(&mut transports);
                    transports = all
                        .iter()
                        .filter_map(|s| {
                            if let Some(i) = old.iter().position(|t| t.session == *s) {
                                Some(old.remove(i))
                            } else {
                                sequence += 1;
                                Transport::new(sequence, s.clone(), &own).ok()
                            }
                        })
                        .collect();
                }
                if let Cmd::Preview(key, button) = cmd {
                    if let Some(p) = transports.iter().find(|p| p.key == key) {
                        let _ = p.press(button);
                    }
                }
                if matches!(cmd, Cmd::Sessions | Cmd::Players) {
                    let next: Vec<_> = transports.iter().filter_map(|p| p.state().ok()).collect();
                    if players != next {
                        players = next;
                        post_players(players.clone());
                    }
                }
                let name = |s: &Session| s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
                let ignored = |s: &Session| {
                    let n = name(s).to_lowercase();
                    n.contains("claude")
                };
                let is_playing = |s: &Session| s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|st| st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing);
                let eligible: Vec<Session> = all.iter().filter(|s| !ignored(s)).cloned().collect();
                if cmd == Cmd::Other && eligible.len() > 1 {
                    let at = watch.as_ref().and_then(|w| eligible.iter().position(|s| name(s) == name(&w.session))).unwrap_or(0);
                    picked = Some(name(&eligible[(at + 1) % eligible.len()]));
                }
                if matches!(cmd, Cmd::Sessions | Cmd::Players | Cmd::Changed | Cmd::Other) || watch.is_none() {
                    let active_playing = eligible.iter().find(|s| is_playing(s)).cloned();
                    let picked_session = picked.as_ref().and_then(|p| eligible.iter().find(|s| name(s) == *p).cloned());
                    let chosen = if matches!(cmd, Cmd::Other) {
                        picked_session
                    } else {
                        picked_session
                            .filter(|s| is_playing(s) || active_playing.is_none())
                            .or(active_playing)
                            .or_else(|| m.GetCurrentSession().ok().filter(|s| !ignored(s)))
                            .or_else(|| eligible.first().cloned())
                    };
                    if let Some(c) = &chosen {
                        if is_playing(c) {
                            picked = Some(name(c));
                        }
                    }
                    let same = matches!((&watch, &chosen), (Some(w), Some(c)) if w.session == *c);
                    if !same {
                        watch = chosen.and_then(|c| Watch::new(c, &own).ok());
                        cmd = Cmd::Song;
                    }
                }
                if let Some(w) = &watch {
                    if cmd == Cmd::Song {
                        if let Ok(p) = w.session.TryGetMediaPropertiesAsync().and_then(|a| a.join()) {
                            let title = p.Title().map(|t| t.to_string()).unwrap_or_default();
                            let artist = p.Artist().map(|t| t.to_string()).unwrap_or_default();
                            let new = p.Thumbnail().ok().and_then(|t| cover(&t));
                            // Keep the same picture object when nothing changed, so nothing is redrawn.
                            let keep = song.0 == title && song.1 == artist && song.2.as_deref() == new.as_ref();
                            if !keep {
                                song = (title, artist, new.map(Arc::new));
                            }
                        }
                    }
                } else {
                    song = Default::default();
                }
                smtc_cache = watch.as_ref().and_then(|w| read(&w.session, &song, all.len()).ok()).filter(|t| !t.title.is_empty());
            }
            let smtc_now = smtc_cache.clone();
            let smtc_playing = smtc_now.as_ref().is_some_and(|t| t.playing);
            let sp_win = if !smtc_playing {
                if spotify_hwnd.is_some() {
                    let found = spotify_window(spotify_hwnd.as_ref());
                    if let Some((h, ref exe, _)) = found {
                        spotify_hwnd = Some((h, exe.clone()));
                    } else {
                        spotify_hwnd = None;
                        last_sp_scan = Instant::now();
                    }
                    found
                } else if last_sp_scan.elapsed() >= Duration::from_secs(4) {
                    last_sp_scan = Instant::now();
                    let found = spotify_window(None);
                    if let Some((h, ref exe, _)) = found {
                        spotify_hwnd = Some((h, exe.clone()));
                    }
                    found
                } else {
                    None
                }
            } else {
                None
            };
            let sp_playing = sp_win.as_ref().is_some_and(|(_, _, t)| t.contains(" - "));
            let using_spotify = if let Some((h, exe, title)) = sp_win {
                if let Some((artist, track)) = title.split_once(" - ") {
                    spotify_last = Some((h, exe, track.trim().to_string(), artist.trim().to_string()));
                    true
                } else if let Some(sp) = &mut spotify_last {
                    sp.0 = h;
                    true
                } else {
                    false
                }
            } else {
                if !smtc_playing {
                    spotify_last = None;
                }
                false
            };
            if using_spotify && matches!(cmd, Cmd::Toggle | Cmd::Next | Cmd::Prev) {
                if let Some((h, ..)) = &spotify_last {
                    spotify_cmd(*h, cmd);
                }
            } else if cmd != Cmd::PollSpotify {
                if let Some(w) = &watch {
                    let s = &w.session;
                    let _ = match cmd {
                        Cmd::Toggle => s.TryTogglePlayPauseAsync().map(|_| ()),
                        Cmd::Next => s.TrySkipNextAsync().map(|_| ()),
                        Cmd::Prev => s.TrySkipPreviousAsync().map(|_| ()),
                        Cmd::Seek(t) => s.TryChangePlaybackPositionAsync((t * TICKS) as i64).map(|_| ()),
                        _ => Ok(()),
                    };
                }
            }
            let now = if using_spotify {
                spotify_last.as_ref().map(|(_, exe, title, artist)| Track {
                    app: exe.clone(),
                    title: title.clone(),
                    artist: artist.clone(),
                    cover: None,
                    playing: sp_playing,
                    position: 0.0,
                    duration: 0.0,
                    at: Instant::now(),
                    can_next: true,
                    can_prev: true,
                    can_seek: false,
                    sources: 1,
                })
            } else {
                smtc_now
            };
            if now != last {
                last = now.clone();
                post(now);
            }
            let wait_ms = if spotify_hwnd.is_some() { 1500 } else { 3000 };
            cmd = match rx.recv_timeout(Duration::from_millis(wait_ms)) {
                Ok(c) => c,
                Err(RecvTimeoutError::Timeout) => Cmd::PollSpotify,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            // Players announce every change several times over.
            while cmd == Cmd::Changed {
                match rx.try_recv() {
                    Ok(c) => cmd = c,
                    Err(_) => break,
                }
            }
        }
    });
    tx
}
