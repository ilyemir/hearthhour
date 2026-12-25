"""Tren ortam sesini üretir: süzülmüş gürültüden uğultu ve ray eklerinin çift takırtısı.
Kullanım: python3 tools/tren_sesi.py assets/tren.ogg   (numpy ve ffmpeg ister)"""
import subprocess, sys
import numpy as np
R = 32000
ARA = 58 / 3 / 12            # ray eki aralığı / hız / kare hızı: sahnedeki sarsıntıyla aynı
N = int(R * ARA * 28)
rng = np.random.default_rng(3)
f = np.fft.rfftfreq(N, 1 / R)
def gurultu(sekil):          # frekansta süzülür, bu yüzden döngü eksizdir
    s = np.fft.irfft(np.fft.rfft(rng.standard_normal(N)) * sekil, N)
    return s / np.sqrt((s**2).mean())
t = np.arange(N) / R
ses = gurultu(1 / (1 + (f / 90) ** 2) * (f > 28)) * 0.55
ses += gurultu(np.exp(-((f - 420) / 260) ** 2)) * 0.10 * (1 + 0.3 * np.sin(2 * np.pi * t * 3 / t[-1]))
vurus_t = np.arange(int(R * 0.16)) / R
for i in range(28):
    for gecikme, guc in ((0, 1.0), (0.17, 0.8), (0.62, 0.5), (0.79, 0.4)):
        b = int((i * ARA + gecikme + rng.normal(0, 0.004)) * R)
        v = np.sin(2 * np.pi * 95 * vurus_t) * np.exp(-vurus_t * 38)
        v += rng.standard_normal(len(vurus_t)) * np.exp(-vurus_t * 95) * 0.35
        v = np.convolve(v, np.ones(9) / 9, "same")
        ses[(np.arange(len(v)) + b) % N] += v * guc * rng.uniform(0.85, 1.1) * 0.9
ses = np.tanh(ses / np.abs(ses).max() * 1.7) * 0.7
subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(R), "-ac", "1", "-i", "-", "-c:a", "libvorbis", "-q:a", "2", sys.argv[1]], input=ses.astype(np.float32).tobytes(), check=True)
