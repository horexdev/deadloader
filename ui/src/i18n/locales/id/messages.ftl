## Notifications

n1 = Deadlock diperbarui. Mod aktif kembali
    .why = Pembaruan itu menghapus baris mod dari gameinfo.gi. deadloader menambahkannya lagi.
n2 = { $name } dipasang dan diaktifkan
n3 = Tersedia { $count } pembaruan mod
n4 = Deadlock sedang berjalan
    .why = Perubahan Anda diterapkan saat Anda menutup game.
    .pending = { $count } perubahan tertunda
n5 =
    { $reason ->
        [completed] Perubahan yang sempat terputus telah diselesaikan
       *[undone] Perubahan yang sempat terputus telah dibatalkan. Folder game Anda kembali seperti semula
    }
n6 = { $count } file di folder mod tidak ditambahkan oleh deadloader
n7 =
    { $when ->
        [today] Offline. Menampilkan katalog yang disimpan pukul { $saved }
       *[earlier] Offline. Menampilkan katalog yang disimpan pada { $saved }
    }
    .why = Unduhan dilanjutkan saat Anda kembali online.
n8 = Profil “{ $name }” diterapkan. { $count } mod diaktifkan
n9 = deadloader { $version } tersedia
n10 = Mode lokal aktif
    .why = Katalog nonaktif dan deadloader tidak terhubung ke internet.
n11 = deadloader dan Deadlock ada di drive yang berbeda, jadi mod disalin
    .why = Ini memakan ruang disk { $size } lebih banyak.
n12 = Deadlock ditutup. { $count } perubahan diterapkan

## Errors: what happened, why, what to do

e1 = deadloader tidak dapat menyimpan datanya.
    .why =
        { $reason ->
            [access_denied] Windows tidak mengizinkan penyimpanan file di folder tempat deadloader.exe berada, misalnya di dalam Program Files.
            [in_use] Program lain, sering kali antivirus, sedang membuka salah satu file deadloader.
           *[other] Windows tidak dapat menyimpan file di folder tempat deadloader.exe berada.
        }
    .todo =
        { $reason ->
            [in_use] Tutup program lain, lalu coba lagi.
           *[other] Pindahkan folder deadloader ke tempat Anda bisa menyimpan file, misalnya D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] Steam tidak terbuka.
       *[other] Deadlock tidak ditemukan.
    }
    .why =
        { $reason ->
            [steam] Steam belum terpasang, atau Windows tidak tahu cara membuka tautan Steam.
           *[other] Steam atau Deadlock belum terpasang, atau folder game telah dipindahkan.
        }
    .todo =
        { $reason ->
            [steam] Buka Steam sendiri dan lanjutkan di sana.
           *[other] Pilih sendiri folder game.
        }
e3 = Program lain mengubah gameinfo.gi.
    .why = File ini tidak sama dengan aslinya. Deadlock Mod Manager sering melakukan ini. deadloader tidak menimpa perubahan program lain.
    .todo = Verifikasi file game di Steam. Setelah itu deadloader menambahkan barisnya.
e4 = Katalog tidak tersedia.
    .why = GameBanana mengubah cara kerja katalognya, dan versi deadloader ini tidak dapat membacanya. Pustaka dan profil Anda tetap berfungsi.
    .todo = Periksa apakah ada pembaruan deadloader, atau coba lagi nanti.
e5 = GameBanana sedang sibuk.
    .why =
        { $reason ->
            [rate_limited] Terlalu banyak permintaan dalam waktu singkat.
            [server] Server GameBanana melaporkan kesalahan.
            [not_working] GameBanana sedang tidak berfungsi dengan baik.
           *[other] Terlalu banyak permintaan, atau terjadi kesalahan server.
        }
    .todo =
        { $wait ->
            [seconds] deadloader mencoba lagi dalam { $retry_in_s } detik.
           *[later] deadloader segera mencoba lagi.
        }
e6 =
    { $reason ->
        [gave_up] Mod tidak terunduh.
       *[other] Unduhan gagal.
    }
    .why =
        { $reason ->
            [local_mode] Mode lokal aktif dan deadloader tidak terhubung ke internet.
            [dns] Alamat server unduhan tidak ditemukan.
            [connect] deadloader tidak dapat terhubung ke server unduhan.
            [tls] Koneksi aman ke server unduhan tidak dapat dibuat.
            [timeout] Server terlalu lama merespons.
            [connection_lost] Koneksi terputus.
            [http_status] Server merespons dengan kesalahan (HTTP { $status }).
            [gave_up] { "" }
           *[other] Unduhan terhenti.
        }
    .todo =
        { $reason ->
            [local_mode] Nyalakan katalog di Pengaturan untuk mengunduh mod.
            [gave_up] Periksa koneksi internet Anda, lalu coba lagi.
           *[other] Unduhan dilanjutkan dari titik terakhir.
        }
e7 = File yang diunduh rusak.
    .why =
        { $reason ->
            [size] Ukurannya tidak cocok dengan yang tercantum di GameBanana.
           *[checksum] Checksum-nya tidak cocok dengan yang tercantum di GameBanana.
        }
    .todo = Unduh ulang file tersebut.
e8 = Arsip tidak dapat diekstrak.
    .why =
        { $reason ->
            [not_an_archive] File ini bukan arsip ZIP, 7z, atau RAR. Mungkin unduhannya tidak lengkap.
            [damaged] Arsip rusak.
            [encrypted] Arsip dilindungi kata sandi.
            [unsupported] Arsip ini menggunakan metode kompresi yang tidak dapat dibaca deadloader.
            [not_a_vpk] { $entry } bukan file .vpk yang valid.
           *[other] Arsip rusak atau menggunakan format yang tidak didukung.
        }
    .todo = Coba file lain dari mod ini, atau laporkan masalahnya kepada pembuatnya.
e9 = Arsip terlalu besar untuk diekstrak dengan aman.
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] Setelah diekstrak, ukurannya akan menjadi { $unpacked }. Batasnya { $limit }.
                   *[no] Setelah diekstrak, ukurannya melebihi { $limit }.
                }
            [too_many_files] Arsip ini berisi { $found } file mod. Batasnya { $limit }.
            [ratio] { $entry } dikompresi lebih dari { $limit } kali, yang merupakan ciri khas arsip berbahaya.
            [memory] Untuk mengekstraknya diperlukan memori { $needed }. Batasnya { $limit }.
           *[other] Arsip ini melampaui salah satu batas keamanan untuk arsip.
        }
    .todo =
        { $reason ->
            [memory] Coba file lain dari mod ini.
            [ratio] Pasang hanya jika Anda memercayai asalnya. Lalu naikkan batasnya di Pengaturan → Lanjutan.
           *[other] Jika Anda memercayainya, naikkan batasnya di Pengaturan → Unduhan.
        }
e10 = Tidak ada file mod di arsip ini.
    .why =
        { $listing ->
            [files] Arsip ini tidak berisi file .vpk, hanya { $contents }.
           *[empty] Arsip ini kosong.
        }
    .todo = Coba file lain dari mod ini. deadloader hanya memasang file mod .vpk.
e11 = Arsip RAR tidak dapat diekstrak di PC ini.
    .why = Alat bawaan Windows tidak dapat membaca RAR ini, dan 7-Zip maupun WinRAR tidak ditemukan.
    .todo = Pasang 7-Zip (gratis), lalu coba lagi. File yang sudah diunduh tetap disimpan.
e12 = Ruang disk tidak cukup.
    .why =
        { $reason ->
            [space] Diperlukan { $needed }, sedangkan ruang kosong hanya { $available }.
           *[full] Disk penuh.
        }
    .todo = Kosongkan sebagian ruang atau hapus versi mod lama di Pustaka, lalu coba lagi.
e13 = Perubahan tidak dapat diterapkan selama Deadlock berjalan.
    .why = Windows mengunci file game selama game berjalan.
    .todo = Tutup Deadlock. deadloader langsung menerapkan perubahan setelahnya.
e14 = Sebuah file mod di pustaka hilang atau rusak.
    .why = File tersebut diubah atau dihapus di luar deadloader.
    .todo = Hapus mod lalu pasang lagi.
e15 = Tautan tidak dapat dibuka.
    .why = Belum ada browser default yang diatur di Windows.
    .todo = Salin tautan dan buka sendiri.
e16 = Permintaan diblokir.
    .why =
        { $reason ->
            [not_https] Server mengalihkan ke alamat tanpa HTTPS. deadloader tidak mengikuti pengalihan seperti itu.
            [bad_redirect] Server mengirim pengalihan yang tidak dapat diikuti deadloader.
            [too_many_redirects] Server melakukan pengalihan terlalu banyak kali.
           *[not_listed] { $host } tidak ada dalam daftar host yang diizinkan, jadi deadloader tidak terhubung ke sana.
        }
    .todo =
        { $reason ->
            [not_listed] Jika Anda memercayai host ini, izinkan di Pengaturan → Lanjutan. Jika tidak, Anda bisa mengabaikan pesan ini.
           *[not_https] Coba lagi nanti.
        }
e17 = Profil tidak dapat diimpor.
    .why =
        { $reason ->
            [newer] Profil ini dibuat oleh versi deadloader yang lebih baru.
            [unreadable] File tidak dapat dibaca. Mungkin file telah dipindahkan, dihapus, atau sedang dibuka oleh program lain.
           *[not_a_profile] File ini bukan profil deadloader.
        }
    .todo =
        { $reason ->
            [newer] Perbarui deadloader, lalu impor ulang profilnya.
            [unreadable] Pastikan file masih ada dan tidak sedang dibuka oleh program lain, lalu coba lagi.
           *[not_a_profile] Pastikan Anda memilih file yang benar.
        }
e18 = File di folder game tidak dapat diubah.
    .why =
        { $reason ->
            [access_denied] Windows menolak akses ke folder game.
            [in_use] Sebuah file sedang digunakan oleh program lain, seperti antivirus atau pengelola mod lain.
           *[other] Windows tidak dapat mengubah file tersebut.
        }
    .todo = Tutup program lain, lalu coba lagi.
e19 = Gambar tidak dapat dimuat.
    .why =
        { $reason ->
            [no_response] Host tidak merespons.
            [not_an_image] File ini bukan gambar.
            [too_large] Gambar terlalu besar.
           *[other] Host tidak mengirimkan gambar yang dapat digunakan.
        }
    .todo = Placeholder tetap ditampilkan. Anda dapat mencoba lagi.
e20 = Terlalu banyak mod yang diaktifkan.
    .why = Game hanya dapat memuat { $free } file mod lagi. Profil ini memerlukan { $wanted }.
    .todo = Nonaktifkan beberapa mod atau pilih lebih sedikit add-on.
e21 = Profil bernama “{ $name }” sudah ada.
    .why = Huruf besar tidak berpengaruh, jadi “Main” dan “main” dianggap nama yang sama.
    .todo = Pilih nama lain.
e22 = “{ $name }” tidak dapat digunakan sebagai nama profil.
    .why = Windows tidak mengizinkannya sebagai nama file. Contohnya: CON, titik di akhir, atau karakter apa pun dari \ / : * ? " < > |.
    .todo = Pilih nama lain.
e23 = deadloader tidak dapat membaca file miliknya, { $file }.
    .why =
        { $reason ->
            [damaged_at] File rusak (baris { $line }, kolom { $column }).
            [damaged] File rusak.
            [newer] File ini dibuat oleh versi deadloader yang lebih baru.
           *[invalid] Isinya tidak sesuai dengan yang diharapkan deadloader.
        }
    .todo =
        { $kind ->
            [settings] Untuk sementara, pengaturan default dipakai. File dibiarkan apa adanya.
            [manifest] Pulihkan manifest.json.bak, atau perbarui deadloader.
           *[other] Pulihkan file dari cadangan, atau perbarui deadloader.
        }
e24 = File ini sudah tidak ada di GameBanana.
    .why = Pembuatnya telah menghapus atau menggantinya.
    .todo = Buka halaman mod untuk memilih file lain, atau periksa apakah ada pembaruan mod.
e25 = GameBanana menolak permintaan.
    .why = Server menjawab dengan kode { $status }. Biasanya ini hanya sementara.
    .todo = Coba lagi nanti. Jika terus terjadi, laporkan di halaman GitHub deadloader.
e26 = Kamera skin ini tidak dapat diperbaiki.
    .why =
        { $reason ->
            [unsupported] Model hero di dalamnya disimpan dengan cara yang tidak dapat ditulis ulang oleh deadloader, jadi tidak ada yang diubah.
            [nothing] deadloader tidak menemukan model hero dengan kamera lama di file ini.
            [unreadable] File di pustaka tidak dapat dibaca.
           *[not_repaired] Salinan yang diperbaiki masih memiliki kamera lama, jadi deadloader membuangnya.
        }
    .todo = Perbarui mod jika pembuatnya punya versi yang lebih baru, atau biarkan nonaktif. File asli tidak diubah.
e27 = Mod tidak terunduh.
    .why = File ini sedang tidak tersedia di GameBanana.
    .todo = Coba lagi nanti atau pilih file lain di halaman mod.
internal = Terjadi kesalahan di dalam deadloader.
    .why = Ini bug di deadloader. Anda tidak melakukan kesalahan apa pun.
    .todo = Coba lagi. Jika terus terjadi, laporkan dan sertakan entri log dari Detail.

## Buttons named in the texts above

action-retry = Coba lagi
action-open-release-page = Buka halaman rilis

## Shared pieces

log-entry = Entri log { $id }
list-more = { $count } lainnya

## Sizes, labelled like Windows Explorer labels them

size-bytes = { $count } byte
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
