## Notifications

n1 = Deadlock diperbarui. Mod aktif kembali
    .why = Setiap pembaruan game mematikan mod. deadloader sudah menyalakannya lagi.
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
           *[other] { "" }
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
            [steam] Mungkin Steam belum terpasang di PC ini.
           *[other] Steam atau Deadlock belum terpasang, atau folder game telah dipindahkan.
        }
    .todo =
        { $reason ->
            [steam] Buka Steam sendiri dan lanjutkan di sana.
           *[other] Pilih sendiri folder game.
        }
e3 = Program lain mengubah file game gameinfo.gi.
    .why = Mod Anda tidak akan dimuat sampai file itu dipulihkan. Deadlock Mod Manager sering mengubahnya.
    .todo = Verifikasi file game di Steam. Sisanya diurus deadloader.
e4 = Katalog tidak bisa ditampilkan.
    .why = Pustaka dan profil Anda tetap berfungsi.
    .todo = Periksa apakah ada pembaruan deadloader, atau coba lagi nanti.
e5 = GameBanana sedang bermasalah.
    .todo =
        { $wait ->
            [seconds] deadloader mencoba lagi dalam { $retry_in_s } detik.
           *[later] deadloader segera mencoba lagi.
        }
e6 =
    { $reason ->
        [local_mode] Mode lokal aktif, jadi deadloader tidak terhubung ke internet.
        [download] Mod tidak terunduh.
       *[other] deadloader tidak bisa terhubung.
    }
    .todo =
        { $reason ->
            [local_mode] Nyalakan katalog di Pengaturan untuk mengunduh mod.
           *[other] Periksa koneksi internet Anda, lalu coba lagi.
        }
e7 = File yang diunduh rusak.
    .todo = Unduh ulang file tersebut.
e8 =
    { $reason ->
        [not_a_vpk] File mod rusak.
       *[damaged] Arsip tidak bisa diekstrak.
    }
    .why =
        { $reason ->
            [not_an_archive] File ini bukan arsip ZIP, 7z, atau RAR.
            [encrypted] Arsip ini dilindungi kata sandi.
            [unsupported] deadloader tidak bisa membuka arsip jenis ini.
            [not_a_vpk] deadloader tidak bisa membaca { $entry }.
           *[damaged] Sepertinya arsip ini rusak.
        }
    .todo =
        { $reason ->
            [encrypted] Ekstrak sendiri, lalu tambahkan file .vpk lewat “Tambah dari PC Anda”.
            [unsupported] Ekstrak sendiri, lalu tambahkan file .vpk lewat “Tambah dari PC Anda”.
           *[damaged] Coba file lain dari mod ini, atau beri tahu pembuatnya.
        }
e9 =
    { $reason ->
        [ratio] Arsip ini mungkin berbahaya.
       *[other] Arsip terlalu besar.
    }
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] Setelah diekstrak, ukurannya akan menjadi { $unpacked }. Batasnya { $limit }.
                   *[no] Setelah diekstrak, ukurannya melebihi { $limit }.
                }
            [too_many_files] Arsip ini berisi { $found } file mod. Batasnya { $limit }.
            [ratio] { $entry } dikemas dengan cara yang sering dipakai arsip berbahaya.
            [memory] { "" }
           *[other] { "" }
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
e11 = deadloader tidak bisa mengekstrak arsip RAR ini.
    .todo = Pasang 7-Zip (gratis), lalu coba lagi. File yang sudah diunduh tetap disimpan.
e12 = Ruang disk tidak cukup.
    .why =
        { $reason ->
            [space] Diperlukan { $needed }, sedangkan ruang kosong hanya { $available }.
           *[full] Disk penuh.
        }
    .todo = Kosongkan sebagian ruang atau hapus versi mod lama di Pustaka, lalu coba lagi.
e13 = Perubahan tidak dapat diterapkan selama Deadlock berjalan.
    .todo = Tutup Deadlock. deadloader langsung menerapkan perubahan setelahnya.
e14 = Sebuah file mod di pustaka hilang atau rusak.
    .todo = Hapus mod lalu pasang lagi.
e15 = Tautan tidak dapat dibuka.
    .why = Belum ada browser default yang diatur di Windows.
    .todo = Salin tautan dan buka sendiri.
e16 =
    { $reason ->
        [bad_address] GameBanana memberikan alamat yang tidak berfungsi.
       *[not_listed]
            { $site ->
                [named] deadloader tidak terhubung ke situs yang tidak dikenal, { $host }.
               *[unnamed] deadloader tidak terhubung ke situs yang tidak dikenal.
            }
    }
    .todo =
        { $reason ->
            [bad_address] Coba lagi nanti.
           *[not_listed] Jika Anda memercayainya, izinkan di Pengaturan → Lanjutan.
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
           *[other] { "" }
        }
    .todo = Tutup program lain, lalu coba lagi.
e19 = Gambar tidak dapat dimuat.
    .todo = Coba lagi nanti.
e20 = Terlalu banyak mod yang diaktifkan.
    .why = Game hanya dapat memuat { $free } file mod lagi. Profil ini memerlukan { $wanted }.
    .todo = Nonaktifkan beberapa mod atau pilih lebih sedikit add-on.
e21 = Profil bernama “{ $name }” sudah ada.
    .why = Huruf besar tidak berpengaruh, jadi “Main” dan “main” dianggap nama yang sama.
    .todo = Pilih nama lain.
e22 = “{ $name }” tidak dapat digunakan sebagai nama profil.
    .todo = Pilih nama lain, tanpa titik di akhir dan tanpa \ / : * ? " < > |.
e23 =
    { $kind ->
        [settings] deadloader tidak bisa membaca pengaturan Anda.
        [manifest] deadloader tidak bisa membaca pustaka Anda.
       *[other] deadloader tidak bisa membaca file miliknya, { $file }.
    }
    .why =
        { $reason ->
            [newer] File ini disimpan oleh versi deadloader yang lebih baru.
           *[damaged] File { $file } rusak.
        }
    .todo =
        { $reason ->
            [newer] Perbarui deadloader.
           *[damaged]
                { $kind ->
                    [settings] Untuk sementara, pengaturan default dipakai. File dibiarkan apa adanya.
                    [manifest] Jika ada file manifest.json.bak di folder deadloader-data, tutup deadloader, hapus manifest.json, lalu ganti nama file .bak menjadi manifest.json.
                   *[other] Jika punya cadangan, pulihkan file dari sana.
                }
        }
e24 = File ini sudah tidak ada di GameBanana.
    .why = Pembuatnya telah menghapus atau menggantinya.
    .todo = Buka halaman mod untuk memilih file lain, atau periksa apakah ada pembaruan mod.
e25 = Ada masalah di pihak GameBanana.
    .todo = Coba lagi nanti. Jika terus terjadi, laporkan di halaman GitHub deadloader.
e26 = Kamera skin ini tidak bisa diperbaiki.
    .todo = Perbarui mod jika ada versi yang lebih baru, atau biarkan nonaktif. File aslinya tidak berubah.
e27 = Mod tidak terunduh.
    .why = File ini sedang tidak tersedia di GameBanana.
    .todo = Coba lagi nanti atau pilih file lain di halaman mod.
internal = Ada yang salah di deadloader.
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
