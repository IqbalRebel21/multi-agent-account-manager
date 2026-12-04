# 叠号 (Multi-Agent Account Manager)

[![LINUX DO](https://img.shields.io/badge/Community-LINUX%20DO-0064e0?style=flat-square)](https://linux.do/)

> **Catatan Terjemahan & Kredit**  
> Repositori ini merupakan terjemahan Bahasa Indonesia dari proyek asli **[ldjx7/multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager/)** karena repositori aslinya belum menyediakan dukungan Bahasa Indonesia. Kredit penuh atas pengembangan aplikasi ini diberikan kepada penulis asli ([ldjx7](https://github.com/ldjx7)).

## Gabung Komunitas AI "叠号"

<p>
  <img src="public/community-qr.jpg" alt="Kode QR Grup QQ 叠号" width="220" />
  <img src="public/community-wechat-qr.jpg" alt="Kode QR Grup WeChat 叠号" width="220" />
</p>

> Laporan masalah · Permintaan adaptasi platform AI baru · Diskusi cara pakai multi-akun｜Grup QQ **`1134249277`** · Pindai QR WeChat untuk bergabung · [Grup Telegram](https://t.me/+MvesIGdQFGxiODk9)

Alat isolasi dan peralihan cepat multi-akun asisten AI lintas platform (macOS / Windows / Android / iOS) yang dibangun dengan Tauri 2. Nama aplikasi setelah dipasang adalah **叠号**.

## Layanan yang Didukung & Fitur Utama

| Layanan | Status | Keterangan |
| --- | --- | --- |
| **Muse · Meta** | Aktif | Isolasi sesi independen, kanal protokol Noise/Protobuf asli (termasuk pengiriman rich media), deteksi email, sinkronisasi detail kuota & kuota tambahan, pratinjau Space |
| **Hark** | Aktif | Isolasi sesi independen, kirim/terima protokol asli & login PKCE browser sistem tanpa salin-tempel, deteksi email, sinkronisasi batas kuota harian/bulanan |
| **Cue (`cue.im`)** | Aktif | Obrolan pribadi & grup protokol streaming RPC + Socket.IO asli, login Google OAuth browser sistem tanpa salin-tempel, sinkronisasi poin kuota harian/tambahan |
| **API Eksternal / CLI Agent** | Obrolan pribadi/grup | API kompatibel OpenAI mendukung obrolan pribadi & grup di semua platform; alat CLI lokal mendukung obrolan pribadi & grup campuran di desktop |

- **Isolasi Multi-Akun Tingkat Asli**: macOS dan iOS (iOS 17+) menggunakan UUID `WKWebsiteDataStore` terpisah, Windows menggunakan `UserDataFolder` WebView2 terpisah, dan Android menggunakan `MULTI_PROFILE` WebView terpisah.
- **Obrolan Pribadi Ringan Asli & Kanal Koneksi Langsung Protokol (Semua Platform)**:
  - **Muse**: Koneksi langsung percakapan & pengiriman multimedia melalui gateway GraphQL dan WebSocket terenkripsi `Noise_XX_25519_AESGCM_SHA256` + protokol Protobuf, dengan fallback otomatis ke WebView jika terbatas atau terjadi kesalahan.
  - **Hark**: Kirim/terima asli & pengambilan lampiran melalui `/api/conversations/main`, `/api/sync/poll`, dan `/api/messages/send`; mendukung pembukaan browser bawaan sistem untuk otorisasi otomatis Hark PKCE + Loopback OAuth dan menulis Cookie subdomain (`.hark.com`) secara langsung tanpa perlu salin-tempel manual.
  - **Cue (`cue.im`)**: Obrolan pribadi, obrolan grup, dan sinkronisasi kuota poin asli melalui RPC `UserService` / `SessionService` dan kanal streaming Socket.IO, mendukung Google OAuth melalui browser bawaan sistem / `ASWebAuthenticationSession` serta akses cepat Token / Cookie.
  - **Kartu Obrolan Ringan (Peralihan Satu Klik Hark / Muse)**: Aktifkan obrolan ringan asli dari ikon ⚡ di baris akun atau di "Pengaturan Akun" (percakapan langsung, persetujuan otomatis & kartu otorisasi interaktif, tautan eksternal Markdown, ekspor percakapan & pencarian teks penuh) untuk menghemat memori WebView di sisi kanan/latar belakang; beralih kembali ke tampilan web kapan saja untuk operasi web yang kompleks.
- **Tata Letak Gaya WeChat / QQ di Seluler (iOS / Android)**:
  - Bilah navigasi bawah tiga tab: **"Pesan"**, **"Kontak"**, **"Saya"**, serta menu cepat `+` di pojok kanan atas; **"Kontak"** menggunakan grup yang dapat dilipat gaya QQ (Grup Saya / Muse / Hark / Cue / Anggota API·CLI) dan pencarian instan; obrolan pribadi dan grup menggunakan tata letak layar penuh yang imersif, avatar simetris kiri-kanan, dan pemisah waktu 5 menit/lintas hari di tengah; sinkronisasi global, pengaturan, tema, manajemen pool proxy, dan pemeriksaan pembaruan disatukan di halaman **"Saya"**.
- **Kolaborasi Obrolan Grup Multi-Akun (Semua Platform)**:
  - Desktop mendukung pencampuran anggota web dan protokol, sedangkan seluler (iOS / Android) berpartisipasi dalam obrolan grup melalui koneksi langsung protokol asli dan OpenAI API; mendukung `@anggota(kanal)` untuk menghindari ambiguitas nama akun yang sama antar kanal, serta tampilan dan unduhan langsung lampiran multimedia pada kanal protokol.
  - Mendukung 3 mode kolaborasi: **Diskusi Paralel**, **Alur Tinjauan**, dan **Estafet A2A**, serta penyebutan `@anggota`, `@kanal`, dan `@semua`; pemilihan akun otomatis per kanal memilih secara cerdas berdasarkan sisa kuota dan mendukung peralihan cooldown otomatis saat gagal.
  - Mendukung fitur orkestrasi lanjutan seperti **Konteks Bersama & Skills**, **Pengaturan Peran Anggota**, **Simpan Kesimpulan Sesi**, **Topik Baru**, dan **Penimpaan Adaptor Pemilih Situs Kustom**; WebView2 di Windows mendukung seret-dan-lepas berkas serta pengambilalihan unduhan.
- **Sinkronisasi Terenkripsi End-to-End Lintas Perangkat (4 Platform Terhubung)**:
  - **Transfer Langsung LAN via Kode QR**: Menyaring antarmuka TUN proxy / kartu jaringan virtual secara otomatis dan mendeteksi IP LAN fisik yang sebenarnya, menggunakan enkripsi end-to-end `AES-256-GCM`, dan otomatis mati setelah 3 menit atau maksimal 3 kali penarikan; iOS / Android mendukung pemindaian kamera asli satu klik untuk menarik dan menggabungkan tanpa menyalin manual.
  - **Kanal Relay Terenkripsi Zero-Knowledge Cloudflare Opsional (Nonaktif Secara Default)**: Dapat diaktifkan secara manual saat berbeda jaringan atau ketika proxy menghalangi koneksi langsung LAN (terhubung ke `https://sync.ldjx7.qzz.io` secara default, atau dapat host sendiri melalui [`relay-worker/`](relay-worker)); setiap transfer menghasilkan kunci 256-bit sekali pakai secara acak di lokal yang hanya disematkan di kode QR/string sinkronisasi, tanpa mengumpulkan data pengguna, server hanya menyimpan ciphertext sementara tanpa bisa mendekripsi, dan langsung dihapus setelah 3 menit atau setelah penarikan selesai.
  - **Sinkronisasi Cloud Terenkripsi End-to-End WebDAV**: Mendukung layanan WebDAV standar seperti Jianguoyun, Nextcloud, AList / OpenList, NAS, dll. (HTTPS wajib untuk jaringan publik, HTTP didukung untuk LAN internal); dienkripsi lokal dengan `AES-256-GCM` sebelum diunggah, kata sandi enkripsi tidak disimpan maupun diunggah, serta mendukung uji koneksi dan penggabungan inkremental.
  - **Berkas Cadangan Terenkripsi `.maam`**: Mendukung ekspor dan impor konfigurasi akun, proxy, zona waktu, obrolan grup, dan status login Cookie wadah terisolasi; penulisan ke disk menggunakan penggabungan inkremental (hanya menambah, tidak menghapus data lokal yang sudah ada).
- **Impor Cookie untuk Login & Deteksi Email (Semua Platform)**:
  - Tempel **array JSON**, **Netscape `cookies.txt`**, atau **header permintaan HTTP `Cookie:`** pada dialog "Tambah Akun" atau "Pengaturan Akun" untuk mengimpornya ke wadah isolasi masing-masing akun (didukung di macOS / Windows / Android / iOS).
  - Impor saat pembuatan akun akan memvalidasi dan menulis Cookie sebelum membuka halaman, sehingga langsung masuk dalam keadaan sudah login.
  - Mengekstrak email asli secara otomatis dari Cookie, data halaman, dan Meta Accounts Center (`accountscenter.meta.com`); jika Cookie yang diimpor tidak menyertakan kredensial `.meta.com` dan email tidak dapat dibaca, akun akan ditandai sebagai "Akun Sudah Login" dengan tombol cepat **"Email tidak ditemukan · Ubah nama manual"** di bawahnya.
- **Penjagaan Koneksi Anti-Limit Proxy Sama & Kontrol Frekuensi Pemeriksaan (Dapat Dikonfigurasi di Desktop)**:
  - Mendukung pengaktifan "Hanya jaga akun aktif saat ini pada proxy yang sama" di **Pengaturan** (aktif secara default): akun platform yang sama tanpa proxy independen atau berbagi proxy yang sama hanya mempertahankan jendela aktif saat ini, dan otomatis melepaskan jendela lama saat beralih akun; matikan untuk mengembalikan pemanasan penuh di latar belakang.
  - Mendukung penyesuaian "Interval penjagaan senyap latar belakang / pemeriksaan kuota" (default 15 menit, mendukung `0–120` menit, atur `0` untuk penyegaran manual saja); saat menyegarkan beberapa akun dengan proxy independen secara manual, permintaan otomatis diberi jeda 1,2 detik.
- **Persetujuan Otomatis Izin Alat (Semua Platform)**:
  - Setelah mengaktifkan "Setujui otomatis permintaan izin" di **Pengaturan** (pojok kiri bawah desktop) atau **Saya → Pengaturan Aplikasi** (seluler), akun penjagaan web desktop dan kanal protokol Muse / Hark (termasuk obrolan pribadi dan grup) akan otomatis mengenali permintaan otorisasi, memprioritaskan izin baca/tulis yang aman, dan memblokir ketat operasi berisiko tinggi seperti hapus, tutup akun, keluar, pembayaran, dan ubah kata sandi.
- **Validasi Status Login & Pemulihan Kondisi Bermasalah**:
  - Memeriksa validitas status login secara aktif dan pasif, otomatis membersihkan sesi yang kedaluwarsa saat terputus; mengenali halaman error atau halaman terbatas lalu menandainya merah sebagai "Status Bermasalah" dengan tombol satu klik **Bersihkan & Login Ulang**, sementara obrolan grup dan pemilihan akun otomatis akan melewati akun bermasalah.
- **Peralihan Akun Cepat, Tray, Proxy & Mode Gelap**:
  - Mendukung pintasan peralihan cepat `⌘1~9` / `Ctrl+1~9` dan `⌘↑`/`⌘↓`/`⌘[`/`⌘]`, pintasan global untuk memanggil/menyembunyikan aplikasi, minimalkan ke tray sistem saat ditutup, serta mode gelap mengikuti sistem.
  - Mendukung proxy HTTP CONNECT / SOCKS5 independen per akun (tanpa autentikasi maupun dengan username/password) serta **Pool Proxy Router Lintas Kanal** (mendukung templat sesi lengket `{account}`, ekspansi rentang port, uji latensi massal, indikator ikon status, dan failover otomatis), mendukung macOS / Windows / iOS, menampilkan sisa masa berlaku Cookie autentikasi, salin Cookie akun saat ini dengan satu klik, serta pembaruan dalam aplikasi dengan verifikasi `SHA-256` dari GitHub Releases.

---

## Panduan Penggunaan Fitur Utama

### 1. Kolaborasi Obrolan Grup Multi-Akun

1. Di desktop, klik **"Obrolan Grup" → "+ Buat Obrolan Grup"** di bilah kiri (di seluler, mulai dari **"Kontak → Grup Saya +"** atau menu `+` di atas), centang anggota yang berpartisipasi atau tambahkan model eksternal melalui **"API/CLI"**.
2. Pada bilah alat atas, Anda dapat mengatur **Konteks Bersama & Skills**, mengedit peran anggota, **Simpan Kesimpulan Sesi**, memulai **Topik Baru**, atau mengonfigurasi **Adaptor Situs**.
3. Di bawah kotak input, pilih mode **Paralel / Alur Tinjauan / Estafet A2A**, ketik pesan, dan gunakan `@anggota`, `@kanal`, atau `Semua Anggota` untuk memulai pertanyaan kolaboratif.

### 2. Impor Cookie untuk Login (Mengatasi Google OAuth yang Tidak Bisa Disematkan)

1. **Perbedaan Dua Cara Impor Cookie (Muse · Meta)**:
   - **Hanya mengimpor Cookie `muse.ai`** (misalnya menyalin header permintaan `Cookie:` atau hanya mengekspor domain tunggal `muse.ai`): Anda dapat **login dan menggunakan obrolan Muse, Space, dan sinkronisasi kuota secara normal**; namun karena halaman `muse.ai` sendiri tidak mengembalikan email dan tidak memiliki kredensial `.meta.com`, **email tidak dapat dikenali secara otomatis** (mengklik "Akun Meta" di pengaturan Muse juga akan berstatus belum login). Akun akan ditampilkan sebagai "Akun Sudah Login", dan Anda dapat mengisi nama catatan saat menambahkan atau mengklik **"Ubah nama manual"** di bawah kartu akun.
   - **Mengimpor Cookie `muse.ai` + `meta.com` sekaligus (Disarankan)**: Selain dapat menggunakan Muse secara normal, aplikasi juga akan **mengenali dan memperbarui email asli secara otomatis dari Meta Accounts Center (`accountscenter.meta.com`)**, dan status "Akun Meta" akan tetap login.
2. **Cara Ekspor Cookie Multi-Domain**: Disarankan menggunakan ekstensi Chrome **Get cookies.txt LOCALLY**, klik **Export All Cookies** (atau klik **Copy** di pojok kanan atas pada halaman `muse.ai` dan `accountscenter.meta.com` lalu gabungkan atas-bawah) untuk mendapatkan Netscape `cookies.txt` atau array JSON, lalu tempel langsung; aplikasi akan menyaring secara otomatis dan hanya mengimpor Cookie dari domain yang diizinkan oleh layanan terkait (`.muse.ai`, `.meta.com`, dll.), sehingga tidak perlu khawatir tercampur situs lain.
3. **Akses Impor**: Klik **"+ Tambah"** di pojok kanan atas bilah layanan, tempel pada bagian **"Impor Cookie (Opsional)"** lalu klik **"Buat dan Buka"** untuk langsung masuk dalam keadaan login; Anda juga dapat menempelkannya di **"Pengaturan Akun (ikon edit)"** pada akun yang sudah ada dan mengklik **"Impor Cookie"** untuk menimpa/memperbarui.

### 3. Sinkronisasi Terenkripsi Lintas Perangkat (Desktop ↔ iOS / Android)

1. **Transfer Langsung LAN via Kode QR (Default)**:
   - Di sisi pengirim, klik **"Buka Berbagi"** pada menu **"Sinkronisasi"** di desktop atau **"Saya → Sinkronisasi Terenkripsi Lintas Perangkat"** di seluler. Aplikasi akan melewati TUN proxy lokal/kartu jaringan virtual dan otomatis memilih IP LAN fisik yang sebenarnya, lalu membuat kode QR berisi sandi (otomatis tutup setelah 3 menit atau maksimal 3 kali penarikan).
   - Di iOS / Android pada LAN yang sama, klik **"Pindai QR untuk Sinkronisasi Langsung"** untuk mengenali, menarik, mendekripsi, dan menggabungkan secara inkremental (setelah sinkronisasi, status akun Cue dan protokol ringan diverifikasi otomatis); di desktop Anda juga dapat menempelkan string sinkronisasi `maam-sync://...` secara langsung.
2. **Kanal Relay Terenkripsi Resmi / Cloudflare (Nonaktif Secara Default, Aktifkan Sesuai Kebutuhan)**:
   - Saat berbeda jaringan atau proxy membatasi koneksi langsung LAN, centang **"Aktifkan Kanal Relay Terenkripsi Resmi / Cloudflare"** secara manual di sisi pengirim (kanal bawaan `https://sync.ldjx7.qzz.io`, atau isi alamat Worker yang di-host sendiri).
   - Setiap sinkronisasi membuat kunci 256-bit sekali pakai secara acak di lokal untuk enkripsi end-to-end `AES-256-GCM`. Kunci hanya ada di fragmen `#` kode QR/string sinkronisasi dan tidak pernah diunggah ke server; server relay tidak mengumpulkan data pengguna, tidak dapat mendekripsi ciphertext, dan otomatis menghapus data secara permanen setelah masa berlaku (3 menit) atau batas penarikan tercapai.
   - Jika ingin host layanan relay sendiri, jalankan `npx wrangler deploy` di direktori `relay-worker/` untuk men-deploy instance Cloudflare Workers + Durable Objects.
3. **Sinkronisasi Cloud WebDAV**:
   - Beralih ke tab **"Sinkronisasi Cloud WebDAV"**, isi alamat WebDAV (untuk Jianguoyun disarankan menentukan subdirektori seperti `https://dav.jianguoyun.com/dav/diehao/`), nama pengguna, dan kata sandi aplikasi. Anda dapat mengklik **"Uji Koneksi"** terlebih dahulu untuk memverifikasi direktori dan izin.
   - Masukkan sandi enkripsi end-to-end minimal 4 karakter (harus sama di kedua perangkat, tidak disimpan secara permanen di lokal dan tidak diunggah), klik **"Enkripsi & Unggah ke WebDAV"** untuk mencadangkan ciphertext, atau klik **"Tarik & Gabungkan dari WebDAV"** di perangkat tujuan untuk menyelesaikan sinkronisasi inkremental.
4. **Berkas Cadangan Terenkripsi `.maam`**:
   - Beralih ke tab **"Berkas Cadangan Terenkripsi"**, atur sandi untuk mengekspor/mengimpor paket terenkripsi `.maam`. Saat penggabungan, data ditulis secara inkremental berdasarkan akun, obrolan grup, dan Agent eksternal tanpa menghapus data yang sudah ada di perangkat penerima.

### 4. Penjagaan Koneksi Proxy Sama & Pengaturan Frekuensi (Desktop)

1. Klik **"Pengaturan"** di pojok kiri bawah untuk mengonfigurasi **"Hanya jaga akun aktif saat ini pada proxy yang sama (mencegah limit multi-akun di IP yang sama)"** (aktif secara default) dan **"Interval penjagaan senyap latar belakang / pemeriksaan kuota (menit)"** (default 15 menit, mendukung `5 / 15 / 30 / Manual saja (0)`).
2. Saat beberapa akun Muse berbagi proxy yang sama atau menggunakan proxy sistem default, membiarkan opsi ini aktif secara default dapat mencegah permintaan bersamaan dari banyak instance memicu pembatasan IP; jika setiap akun sudah dikonfigurasi dengan proxy keluar independen, Anda dapat mematikan sakelar isolasi untuk mengembalikan pemanasan penuh di latar belakang.
3. Perangkat seluler iOS / Android hanya membuka satu sesi akun aktif setiap kali digunakan dan langsung menutupnya saat kembali, tanpa penjagaan latar belakang maupun polling terjadwal, sehingga tidak perlu konfigurasi tambahan.

### 5. Konfigurasi Proxy Terpisah untuk Setiap Akun (Pool Proxy / Resin / Clash Verge)

#### Cara 1: "Pool Proxy Router" Bawaan (Disarankan, Mendukung Pemetaan Banyak-ke-Banyak & Routing Lengket)

1. Di bagian atas daftar layanan terkait, klik **"Pool Proxy" → "+ Pool Baru"**, lalu isi daftar node (mendukung satu per baris, ekspansi rentang port, dan templat sesi lengket `{account}`):

   ```text
   http://{account}:TOKEN@127.0.0.1:2260
   http://127.0.0.1:17891-17895
   socks5://user:pass@1.2.3.4:1080
   ```

2. Klik **"Uji Kecepatan Semua"** untuk memeriksa latensi node secara massal, centang akun yang ingin ditautkan (mendukung penerapan otomatis zona waktu default), lalu simpan.
3. 叠号 akan memprioritaskan penetapan node keluar tetap untuk akun dalam pool yang sama (routing lengket) dan otomatis melakukan failover jika node bermasalah. Ikon pada kartu akun akan menampilkan status proxy online/offline/belum dikonfigurasi. Dengan format `http://{account}:TOKEN@host:port` dari gateway pool proxy [Resin](https://github.com/Resinat/Resin), Anda tidak perlu lagi memelihara skrip aturan multi-port secara manual.

#### Cara 2: Menautkan Multi-Port Clash Verge per Akun (Windows / macOS)

1. **Tambahkan Skrip Ekstensi Global**: Buka **Clash Verge**, masuk ke halaman **"Langganan (Profiles)"** di sebelah kiri, temukan **"Global Extension Script"**, klik kanan dan pilih **"Edit File"**, lalu masukkan skrip berikut:

   <p align="center">
     <img src="docs/screenshots/clash-verge-script.jpg" alt="Edit skrip ekstensi global Clash Verge" width="76%" />
   </p>

   ```js
   function main(config) {
     const count = 5;          // Jumlah proxy dapat diubah sesuai kebutuhan
     const startPort = 17891;  // Nomor port awal dapat diubah sesuai kebutuhan
     const allNames = (config.proxies || []).map(p => p.name);

     const accGroups = [];
     const accListeners = [];
     for (let i = 1; i <= count; i++) {
       const name = `Akun${i}Keluar`;
       accGroups.push({ name, type: "select", proxies: [...allNames] });
       accListeners.push({
         name: `acc${i}`,
         type: "http",
         port: startPort + i - 1,
         listen: "127.0.0.1",
         proxy: name,
       });
     }

     config["proxy-groups"] = [...accGroups, ...(config["proxy-groups"] || [])];
     config.listeners = [...(config.listeners || []), ...accListeners];
     return config;
   }
   ```

2. **Pilih Node untuk Setiap Grup Keluar**: Setelah menyimpan dan mengaktifkan skrip, di halaman **"Proxy"** sebelah kiri Clash Verge akan muncul grup kebijakan seperti `Akun1Keluar`, `Akun2Keluar`, dst. Pilih node proxy yang berbeda untuk masing-masing grup.

   <p align="center">
     <img src="docs/screenshots/clash-verge-groups.jpg" alt="Pilih node berbeda untuk setiap grup kebijakan akun di Clash Verge" width="76%" />
   </p>
3. **Tautkan Port di 叠号 dan Uji**: Buka **"Pengaturan Akun"** pada akun terkait di 叠号, isi alamat proxy lokal pada **"Proxy HTTP CONNECT"** (misalnya `http://127.0.0.1:17891` – `http://127.0.0.1:17895`, setiap port mewakili satu node keluar), lalu klik **"Uji Koneksi"** hingga berhasil; Anda juga dapat mengatur **"Zona Waktu Kustom"** di bawahnya sesuai kebutuhan.

> **Catatan Platform**: Karena batasan mekanisme sistem Android, konfigurasi proxy terpisah per akun belum didukung di Android; Shadowrocket di macOS / iOS tidak mendukung pemisahan traffic berdasarkan port, sehingga disarankan menggunakan klien berbasis Clash yang mendukung multi `listeners` inbound dengan logika konfigurasi yang serupa.

<p align="center">
  <img src="docs/screenshots/proxy-muse1.jpg" alt="Konfigurasi proxy independen Muse1" width="240" />
  <img src="docs/screenshots/proxy-muse2.jpg" alt="Konfigurasi proxy independen Muse2" width="240" />
  <img src="docs/screenshots/proxy-muse3.jpg" alt="Konfigurasi proxy independen Muse3" width="240" />
</p>

---

## Pratinjau Antarmuka

### Fitur Utama (Desktop)

<p align="center">
  <img src="docs/screenshots/desktop-group-chat.png" alt="Kolaborasi obrolan grup multi-akun (Estafet A2A & Agent Eksternal)" width="32%" />
  <img src="docs/screenshots/desktop-cookie-import.png" alt="Impor Cookie langsung saat menambah akun" width="32%" />
  <img src="docs/screenshots/desktop-auto-approve-settings.png" alt="Pengaturan desktop & persetujuan otomatis izin alat" width="32%" />
</p>

### macOS

<p align="center">
  <img src="docs/screenshots/macos-muse.png" alt="Manajemen multi-akun Muse & sinkronisasi kuota di macOS" width="49%" />
  <img src="docs/screenshots/macos-hark.png" alt="Akun Hark & batas kuota ganda di macOS" width="49%" />
</p>

### Windows

<p align="center">
  <img src="docs/screenshots/windows-muse.png" alt="Manajemen multi-akun Muse & sinkronisasi kuota di Windows" width="49%" />
  <img src="docs/screenshots/windows-hark.png" alt="Akun Hark & batas kuota ganda di Windows" width="49%" />
</p>

### Android

<p align="center">
  <img src="docs/screenshots/android-muse-accounts.png" alt="Multi-akun Muse & kuota di Android" width="210" />
  <img src="docs/screenshots/android-hark-accounts.png" alt="Akun Hark & batas kuota ganda di Android" width="210" />
  <img src="docs/screenshots/android-muse-chat.png" alt="Antarmuka isolasi sesi independen di Android" width="210" />
  <img src="docs/screenshots/android-update-modal.png" alt="Pemeriksaan pembaruan dalam aplikasi di Android" width="210" />
</p>

---

## Unduh & Pemasangan

Buka [GitHub Releases](https://github.com/ldjx7/multi-agent-account-manager/releases) untuk mengunduh paket pemasangan sesuai platform Anda:

| Platform | Berkas Unduhan | Arsitektur / Persyaratan Sistem |
| --- | --- | --- |
| macOS | `account-manager-macos-universal.dmg` | Apple Silicon & Intel (macOS 14.0+) |
| Windows | `account-manager-windows-x64-setup.exe` | x64 (Windows 10 / 11) |
| Android | `account-manager-android-universal-release.apk` | ABI Universal (Android 7.0+) |
| iOS | `account-manager-ios-unsigned.ipa` | Paket arm64 belum ditandatangani (iOS 17.0+, perlu self-sign) |

> `account-manager-macos-universal.app.tar.gz` hanya digunakan untuk pembaruan otomatis dalam aplikasi macOS. Untuk pemasangan pertama kali, silakan unduh `.dmg`.

### Catatan Pemasangan macOS

1. **Seret ke Folder Applications**: Setelah membuka `account-manager-macos-universal.dmg`, pastikan untuk menyeret `叠号.app` ke folder `/Applications` sebelum menjalankannya. Jangan menjalankan langsung dari image DMG yang ter-mount, karena pembaruan otomatis dalam aplikasi tidak dapat menulis penggantian dan akan membuka folder hasil ekstrak untuk penggantian manual.
2. **Peringatan `"叠号" is damaged and can't be opened` atau `Developer cannot be verified`**:
   - Karena tidak ditandatangani dengan sertifikat developer berbayar Apple dan Notarization, macOS Gatekeeper menambahkan atribut karantina `com.apple.quarantine` pada aplikasi yang diunduh dari browser sehingga memicu peringatan "rusak".
   - **Solusi 1 (Disarankan, hapus atribut karantina via Terminal)**:

     ```bash
     xattr -rd com.apple.quarantine /Applications/叠号.app
     ```

     Jika muncul pesan izin tidak mencukupi, gunakan:

     ```bash
     sudo xattr -rd com.apple.quarantine /Applications/叠号.app
     ```

   - **Solusi 2 (Izinkan melalui Pengaturan Sistem)**: Klik "Batal" terlebih dahulu, lalu buka **Pengaturan Sistem → Privasi & Keamanan**, gulir ke bagian bawah untuk menemukan peringatan yang diblokir, dan klik **"Tetap Buka"**.
   - Jika membuka `.dmg` langsung juga memunculkan peringatan, jalankan `xattr -d com.apple.quarantine ~/Downloads/account-manager-macos-universal.dmg` di Terminal terlebih dahulu.
3. **Penyimpanan Data**: Konfigurasi akun disimpan di `~/Library/Application Support/com.ldjx.accountmanager/`, dan status login Web disimpan di `WKWebsiteDataStore` sistem. Pemasangan ulang atau pembaruan dalam aplikasi tidak akan menghapus akun yang sudah login.

### Catatan Pemasangan Windows

1. **Pemblokiran Keamanan SmartScreen ("Windows protected your PC")**:
   - Karena paket pemasangan tidak ditandatangani dengan sertifikat EV/OV berbayar, saat pertama kali menjalankan `account-manager-windows-x64-setup.exe`, Microsoft Defender SmartScreen mungkin menampilkan jendela peringatan.
   - Klik **"More info" (Info selengkapnya)**, lalu klik **"Run anyway" (Tetap jalankan)** untuk memasang secara normal.
2. **Positif Palsu Antivirus & Verifikasi Hash**:
   - Jika antivirus memblokir secara keliru, periksa hash resmi pada `platforms.windows.sha256` di `latest.json` pada halaman Release, lalu cocokan dengan berkas lokal sebelum mengizinkannya:

     ```powershell
     Get-FileHash .\account-manager-windows-x64-setup.exe -Algorithm SHA256
     ```

3. **Ketergantungan WebView2 Runtime**:
   - Bergantung pada Microsoft Edge WebView2 Runtime bawaan sistem. Windows 11 sudah menyertakannya secara default; untuk sebagian Windows 10 versi lama atau yang dipangkas, jika layar kosong atau gagal terbuka saat pertama kali dijalankan, silakan unduh "Evergreen Standalone Installer (x64)" dari [halaman resmi Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/).
4. **Izin Pemasangan & Penyimpanan Data**:
   - Jika memasang ke direktori yang dilindungi sistem, diperlukan otorisasi UAC. Konfigurasi akun dan direktori data WebView2 independen masing-masing akun disimpan di `%APPDATA%\com.ldjx.accountmanager\`, sehingga pemasangan ulang atau pembaruan dalam aplikasi tidak akan menghapus status login yang ada.

### Catatan Pemasangan Android

1. **Izinkan Pemasangan Aplikasi dari Sumber Tidak Dikenal**: Saat pertama kali memasang `.apk` maupun saat menggunakan pembaruan dalam aplikasi, sistem akan meminta izin "Izinkan pemasangan dari sumber tidak dikenal". Setelah diizinkan, kembali untuk memicu installer sistem.
2. **Persyaratan Kernel WebView**: Isolasi multi-akun bergantung pada kemampuan `MULTI_PROFILE` dari Android System WebView; jika muncul pesan tidak didukung, perbarui Android System WebView (atau Chrome) melalui toko aplikasi atau pembaruan sistem.
3. **Konsistensi Tanda Tangan**: Semua Release APK ditandatangani dengan kunci rilis tetap, sehingga dapat langsung menimpa/memperbarui versi lama dan mempertahankan semua status login multi-akun.

### Catatan Pemasangan iOS

1. **Pemasangan Self-Sign**: `account-manager-ios-unsigned.ipa` adalah build tanpa tanda tangan; Anda dapat menggunakan **Sideloadly / SideStore / AltStore** dengan Apple ID pribadi untuk menandatangani dan memasangnya ke iPhone (memerlukan iOS 17.0+).
2. **Percayai Sertifikat Saat Pertama Kali Dibuka**: Jika muncul pesan "Untrusted Developer" saat pertama kali dibuka, buka **Pengaturan → Umum → VPN & Manajemen Perangkat** untuk mempercayai sertifikat developer terkait (untuk iOS 16+ jika diminta mengaktifkan Mode Pengembang, buka **Pengaturan → Privasi & Keamanan → Mode Pengembang**, aktifkan lalu mulai ulang perangkat).
3. **Perpanjangan 7 Hari & Penyimpanan Data**: Masa berlaku tanda tangan Apple ID gratis adalah 7 hari. Sebelum kedaluwarsa, tanda tangani ulang/perpanjang menggunakan alat dan akun yang sama di tempat yang sama untuk mempertahankan akun lokal dan status login (dapat juga diperpanjang secara nirkabel melalui SideStore).
4. **Keterangan Izin**: Saat menggunakan fitur sinkronisasi transfer langsung via pindai QR, berikan izin **"Kamera"** dan **"Jaringan Lokal"** sesuai dialog sistem.

---

## Pembaruan Dalam Aplikasi & Rilis

- **Pemeriksaan Pembaruan di Klien**: Di desktop, klik tombol **"Perbarui"** di bagian bawah bilah kiri; di seluler, buka **"Saya → Periksa Pembaruan"** untuk memeriksa versi terbaru, mengunduh, memverifikasi, dan memasang dengan satu klik (iOS mengarahkan ke halaman rilis untuk mengunduh IPA terbaru); aplikasi juga melakukan pemeriksaan senyap sekali saat dimulai dan menampilkan titik merah jika ada pembaruan.
- **Merilis Versi Baru bagi Pengelola**:
  1. Perbarui nomor versi aplikasi secara bersamaan di `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, dan `src-tauri/tauri.conf.json`.
  2. Commit dan push tag `v*` (GitHub Actions akan otomatis mengompilasi paket untuk keempat platform: macOS / Windows / Android / iOS, membuat `latest.json`, dan membuat Release):

     ```bash
     git tag v0.3.0
     git push origin v0.3.0
     ```

---

## Pengembangan Lokal

Persyaratan lingkungan: Node.js 22+, Rust 1.85+; build Android memerlukan konfigurasi Android SDK dan NDK 26+; build iOS memerlukan Xcode di macOS.

```bash
npm ci
npm run tauri -- dev
npm run tauri -- build
bash scripts/build-ios-ipa.sh
cd relay-worker && npx wrangler deploy
```

---

## Referensi & Ucapan Terima Kasih

- [qybaihe/botark](https://github.com/qybaihe/botark): Menjadi referensi konsep workbench koneksi langsung protokol asli untuk menyempurnakan kemampuan Muse (Noise + Protobuf), kirim/terima sesi asli Hark, dan pengiriman protokol rich media.
- [Resinat/Resin](https://github.com/Resinat/Resin): Menjadi referensi desain routing lengket (Sticky Session) gateway pool proxy dan pemisahan sesi `{account}` untuk membangun pool proxy router bawaan 叠号 serta mekanisme failover otomatis.
- Proyek ini bergabung dengan dan berterima kasih kepada komunitas sumber terbuka [LINUX DO](https://linux.do/), serta dirilis di bawah lisensi [Apache-2.0](LICENSE).
