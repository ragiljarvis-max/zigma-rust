# Port & Akses Jaringan

## Port

| Item | Nilai |
|---|---|
| Port default | **40111** |
| Rentang valid | 10000–65535 |
| Ubah | `zigma port 40120` (tersimpan di `~/.config/zigma/config`) |
| Override sekali jalan | `zigma-go -port 40120` |

Port default disimpan di konfigurasi script, bukan di kode. Binary tetap memakai
`-port` (default bawaan `40111`).

## Bind (alamat)

Host ini punya tiga antarmuka:

| Interface | Alamat | Catatan |
|---|---|---|
| loopback | `127.0.0.1` | lokal & `ssh -L` |
| tailscale0 | `100.80.63.55` | tailnet (privat) |
| eth0 | `103.150.61.175` | **IP publik — jangan bind di sini** |

`zigma start` memakai **`127.0.0.1,<tailscale-ip>`** (multi-bind), bukan
`0.0.0.0`. Alasannya: API ZIGMA **belum punya autentikasi**, sehingga membuka
`0.0.0.0` sama dengan mengekspos data ke internet. Bila Tailscale tidak aktif,
script otomatis hanya bind `127.0.0.1`.

## URL

- Lokal: <http://localhost:40111>
- Tailscale: <http://100.80.63.55:40111> / <http://rhel-prod-01.tailce18a1.ts.net:40111>
- SSH tunnel (dari perangkat lain):
  ```sh
  ssh -L 40111:127.0.0.1:40111 garybully@rhel-prod-01
  # lalu buka http://localhost:40111
  ```
  Cetak perintah siap pakai: `zigma ssh`.

## Auto-stop idle

- Default **3 jam** sejak request terakhir (`-idle 3h`).
- `/healthz` dan `/api/v1/state` **tidak** dihitung sebagai aktivitas, jadi
  `zigma status` tidak memperpanjang umur server.
- Shutdown hanya jika tidak ada request berjalan (inflight 0).
- Ubah: `zigma idle 2h` / `zigma idle 0` (nonaktif), lalu `zigma restart`.
- Sisa waktu terlihat di `zigma status` (`idle_shutdown_at`).

**Tidak ada autostart / systemd / linger.** Server hidup hanya saat
`zigma start` dan mati otomatis saat idle atau `zigma stop`.

## Perintah

| Perintah | Fungsi |
|---|---|
| `zigma` | menu interaktif |
| `zigma start` | jalankan detached (bin terbaru, localhost + tailscale) |
| `zigma stop` | hentikan |
| `zigma restart` | stop + start |
| `zigma status` | versi, PID, port, health, idle, URL |
| `zigma url` | URL lokal/tailscale + `ssh -L` |
| `zigma ssh` | cetak perintah `ssh -L` |
| `zigma logs [-f]` | log (follow opsional) |
| `zigma kill-port` | bunuh **hanya** proses ZIGMA di port itu |
| `zigma port [N]` | lihat/ubah port |
| `zigma idle [DUR]` | lihat/ubah idle timeout |
| `zigma update` | `git pull` + `./build.sh` |

File: config `~/.config/zigma/config`; log & PID `~/.local/state/zigma/`.

## Keamanan

- Jangan pakai `tailscale funnel` / bind `0.0.0.0` selama belum ada autentikasi.
- Akses tailnet bergantung pada ACL tailnet Anda.
- `zigma kill-port` menolak membunuh proses non-ZIGMA.
