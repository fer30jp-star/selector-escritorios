//! Estado del equipo, leído directamente del núcleo (`/proc` y `/sys`).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Estado {
    /// porcentajes
    pub cpu: f64,
    pub gpu: f64,
    pub ram: f64,
    pub vram: f64,
    /// grados; 0 si no hay sensor
    pub temp: f64,
    pub temp_gpu: f64,
    /// bytes por segundo
    pub bajada: f64,
    pub subida: f64,
}

pub struct Datos {
    cpu: (u64, u64),
    red: (u64, u64, Instant),
    gpu: Option<PathBuf>,
    temp: Option<PathBuf>,
    temp_gpu: Option<PathBuf>,
}

fn leer(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}
fn numero(p: &Path) -> f64 {
    leer(p).trim().parse().unwrap_or(0.0)
}
fn carpetas(d: &str) -> Vec<PathBuf> {
    let mut v: Vec<_> = fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort();
    v
}

/// (ocupado, total) desde la primera línea de /proc/stat
fn cpu(t: &str) -> (u64, u64) {
    let v: Vec<u64> = t.lines().next().unwrap_or("").split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
    let total: u64 = v.iter().sum();
    (total - v.get(3).unwrap_or(&0) - v.get(4).unwrap_or(&0), total)
}

fn ram(t: &str) -> f64 {
    let de = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(0.0);
    let total = de("MemTotal:");
    if total > 0.0 { 100.0 * (total - de("MemAvailable:")) / total } else { 0.0 }
}

/// (recibidos, enviados) sumando solo las tarjetas de red reales
fn red(t: &str, real: impl Fn(&str) -> bool) -> (u64, u64) {
    t.lines().filter_map(|l| l.split_once(':')).filter(|(n, _)| real(n.trim())).fold((0, 0), |(b, s), (_, v)| {
        let v: Vec<u64> = v.split_whitespace().map(|x| x.parse().unwrap_or(0)).collect();
        (b + v.first().unwrap_or(&0), s + v.get(8).unwrap_or(&0))
    })
}
fn red_ahora() -> (u64, u64) {
    red(&leer(Path::new("/proc/net/dev")), |n| Path::new("/sys/class/net").join(n).join("device").exists())
}

/// Como lo escribe KDE: `1.2 KiB/s`
pub fn velocidad(b: f64) -> String {
    let (mut v, mut i) = (b, 0);
    while v >= 1024.0 && i < 3 {
        v /= 1024.0;
        i += 1;
    }
    format!("{v:.1} {}/s", ["B", "KiB", "MiB", "GiB"][i])
}

impl Datos {
    pub fn new() -> Self {
        let gpu = carpetas("/sys/class/drm").into_iter().map(|c| c.join("device")).find(|d| d.join("gpu_busy_percent").exists());
        let temp_gpu = gpu.as_ref().and_then(|g| carpetas(g.join("hwmon").to_str()?).first().map(|h| h.join("temp1_input")));
        let temp = carpetas("/sys/class/hwmon").into_iter().find(|h| ["k10temp", "coretemp", "zenpower"].contains(&leer(&h.join("name")).trim())).map(|h| h.join("temp1_input"));
        let (b, s) = red_ahora();
        Datos { cpu: cpu(&leer(Path::new("/proc/stat"))), red: (b, s, Instant::now()), gpu, temp, temp_gpu }
    }

    /// Uso desde la última lectura.
    pub fn leer(&mut self) -> Estado {
        let antes = std::mem::replace(&mut self.cpu, cpu(&leer(Path::new("/proc/stat"))));
        let total = self.cpu.1.saturating_sub(antes.1);
        let (b, s) = red_ahora();
        let (b0, s0, t0) = std::mem::replace(&mut self.red, (b, s, Instant::now()));
        let seg = self.red.2.duration_since(t0).as_secs_f64().max(0.001);
        let gpu = |f: &str| self.gpu.as_ref().map_or(0.0, |g| numero(&g.join(f)));
        let grados = |p: &Option<PathBuf>| p.as_ref().map_or(0.0, |p| numero(p) / 1000.0);
        let vram = gpu("mem_info_vram_total");
        Estado {
            cpu: if total > 0 { 100.0 * self.cpu.0.saturating_sub(antes.0) as f64 / total as f64 } else { 0.0 },
            gpu: gpu("gpu_busy_percent").clamp(0.0, 100.0),
            ram: ram(&leer(Path::new("/proc/meminfo"))),
            vram: if vram > 0.0 { (100.0 * gpu("mem_info_vram_used") / vram).min(100.0) } else { 0.0 },
            temp: grados(&self.temp),
            temp_gpu: grados(&self.temp_gpu),
            bajada: b.saturating_sub(b0) as f64 / seg,
            subida: s.saturating_sub(s0) as f64 / seg,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_el_nucleo() {
        assert_eq!(cpu("cpu  10 1 5 100 4 2 3 0 9 9\ncpu0 1"), (21, 125));
        assert_eq!(ram("MemTotal:  1000 kB\nMemFree: 1 kB\nMemAvailable:  250 kB\n"), 75.0);
        let t = "Inter-| Receive\n face |bytes\n lo: 9 0 0 0 0 0 0 0 9 0\n eth0: 100 0 0 0 0 0 0 0 50 0\n";
        assert_eq!(red(t, |n| n == "eth0"), (100, 50));
    }

    #[test]
    fn velocidades() {
        assert_eq!(velocidad(0.0), "0.0 B/s");
        assert_eq!(velocidad(1536.0), "1.5 KiB/s");
        assert_eq!(velocidad(3.0 * 1048576.0), "3.0 MiB/s");
    }
}
