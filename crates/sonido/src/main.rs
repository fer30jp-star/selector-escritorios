//! Espectro de lo que suena en el equipo, servido en 127.0.0.1 como 48 números de 0 a 100.
//! Solo salen niveles (nunca el audio), y termina solo tras unos segundos sin consultas.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const PORT: u16 = 47831;
const RATE: f32 = 44100.0;
const N: usize = 2048;
const HOP: usize = 1024;
const BANDS: usize = 48;
const IDLE: u64 = 12;

/// FFT radix-2 en el sitio.
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f32::consts::PI / len as f32;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (ang * k as f32).sin_cos();
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - tr, im[a] - ti);
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// Niveles (0-100) en bandas logarítmicas de 45 Hz a 14 kHz.
fn bands(samples: &[f32]) -> [f32; BANDS] {
    let mut re: Vec<f32> = samples
        .iter()
        .enumerate()
        .map(|(i, x)| x * (0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / N as f32).cos()))
        .collect();
    let mut im = vec![0.0; N];
    fft(&mut re, &mut im);
    let edge = |b: usize| 45.0 * (14000.0f32 / 45.0).powf(b as f32 / BANDS as f32) * N as f32 / RATE;
    std::array::from_fn(|b| {
        let lo = (edge(b) as usize).max(1);
        let hi = (edge(b + 1) as usize).max(lo + 1).min(N / 2);
        let peak = (lo..hi).map(|k| re[k].hypot(im[k])).fold(0.0, f32::max) / (N as f32 / 4.0);
        // De -62 dB a -10 dB, con algo de realce en los agudos.
        let db = 20.0 * peak.max(1e-7).log10() + b as f32 * 0.25;
        ((db + 62.0) / 52.0 * 100.0).clamp(0.0, 100.0)
    })
}

fn default_sink() -> String {
    let o = Command::new("pactl").arg("get-default-sink").stderr(Stdio::null()).output();
    o.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

fn capture(sink: &str) -> std::io::Result<Child> {
    let src = if sink.is_empty() { "@DEFAULT_MONITOR@".to_string() } else { format!("{sink}.monitor") };
    Command::new("parec")
        .args(["-d", &src, "--format=s16le", "--rate=44100", "--channels=1", "--latency-msec=30", "--client-name=Barra de sonido"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
}

type Levels = Arc<Mutex<([f32; BANDS], Instant)>>;

/// Lee el audio para siempre; si se cambia de altavoces, vuelve a empezar con los nuevos.
fn listen(levels: Levels, child: Arc<Mutex<Option<Child>>>) {
    loop {
        let sink = default_sink();
        if let Ok(mut c) = capture(&sink) {
            let mut out = c.stdout.take().unwrap();
            *child.lock().unwrap() = Some(c);
            let watched = child.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(4));
                let mut g = watched.lock().unwrap();
                let Some(c) = g.as_mut() else { return };
                if !matches!(c.try_wait(), Ok(None)) {
                    return;
                }
                let now = default_sink();
                if !now.is_empty() && now != sink {
                    let _ = c.kill();
                    return;
                }
            });
            let mut window = vec![0.0f32; N];
            let mut raw = [0u8; HOP * 2];
            while out.read_exact(&mut raw).is_ok() {
                window.copy_within(HOP.., 0);
                for (w, b) in window[N - HOP..].iter_mut().zip(raw.chunks_exact(2)) {
                    *w = i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0;
                }
                let new = bands(&window);
                let mut l = levels.lock().unwrap();
                for (o, n) in l.0.iter_mut().zip(new) {
                    *o = n.max(*o * 0.86); // sube de golpe y baja suave
                }
                l.1 = Instant::now();
            }
            if let Some(mut c) = child.lock().unwrap().take() {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn serve(s: TcpStream, levels: Levels, last: Arc<AtomicU64>, start: Instant) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(8)))?;
    s.set_nodelay(true)?;
    let mut out = s.try_clone()?;
    let mut lines = BufReader::new(s.take(1 << 24));
    loop {
        let mut head = 0;
        loop {
            let mut l = String::new();
            if lines.by_ref().take(4096).read_line(&mut l)? == 0 {
                return Ok(());
            }
            head += 1;
            if l.trim().is_empty() {
                break;
            }
            if head > 60 {
                return Ok(());
            }
        }
        last.store(start.elapsed().as_secs(), Ordering::Relaxed);
        let l = levels.lock().unwrap();
        let fresh = l.1.elapsed() < Duration::from_millis(400);
        let body = l.0.iter().map(|v| if fresh { v.round() as u32 } else { 0 }.to_string()).collect::<Vec<_>>().join(" ");
        drop(l);
        write!(out, "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nCache-Control: no-store\r\nContent-Length: {}\r\n\r\n{body}", body.len())?;
    }
}

fn main() {
    let Ok(listener) = TcpListener::bind(("127.0.0.1", PORT)) else { return }; // ya hay otro en marcha
    let start = Instant::now();
    let levels: Levels = Arc::new(Mutex::new(([0.0; BANDS], Instant::now())));
    let last = Arc::new(AtomicU64::new(0));
    let child = Arc::new(Mutex::new(None));
    {
        let (l, c) = (levels.clone(), child.clone());
        std::thread::spawn(move || listen(l, c));
    }
    {
        let last = last.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(2));
            if start.elapsed().as_secs().saturating_sub(last.load(Ordering::Relaxed)) > IDLE {
                if let Some(mut c) = child.lock().unwrap().take() {
                    let _ = c.kill();
                }
                std::process::exit(0);
            }
        });
    }
    for s in listener.incoming().flatten() {
        let (l, t) = (levels.clone(), last.clone());
        std::thread::spawn(move || serve(s, l, t, start));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_tono_cae_en_su_banda() {
        let s: Vec<f32> = (0..N).map(|i| 0.5 * (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / RATE).sin()).collect();
        let b = bands(&s);
        let top = (0..BANDS).max_by(|x, y| b[*x].total_cmp(&b[*y])).unwrap();
        let want = ((1000.0f32 / 45.0).ln() / (14000.0f32 / 45.0).ln() * BANDS as f32) as usize;
        assert!(top.abs_diff(want) <= 1, "{top} {want}");
        assert!(b[top] > 80.0 && b[2] < 20.0);
    }

    #[test]
    fn silencio() {
        assert!(bands(&[0.0; N]).iter().all(|x| *x < 1.0));
    }
}
