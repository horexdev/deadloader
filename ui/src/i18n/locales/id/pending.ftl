# The Library's pending changes (S9), foreign files (F9, D11), gameinfo.gi (D10) and updates (D5).
library-close = Tutup
library-apply = Terapkan
library-apply-profile = Terapkan { $name }
library-discard-all = Buang semua
library-discarded = Perubahan dibuang
library-bring-back = Kembalikan
library-keep = Pertahankan { $name }
library-keep-applied = Pertahankan perubahan yang diterapkan
library-undo-this = Urungkan perubahan ini
library-undo-all = Urungkan semua
library-close-to-apply = Tutup Deadlock untuk menerapkan perubahan
library-play-applies = Main juga menerapkannya
library-applied-title = Perubahan diterapkan
library-nothing-pending = Tidak ada yang tertunda
library-all-in-game = Semua isi profil { $name } sudah ada di game.
library-running-sub = Deadlock sedang berjalan, jadi Windows mengunci file-filenya. Perubahan ini diterapkan saat Anda menutup game.
library-waiting-sub = Perubahan ini belum ada di folder game. Terapkan sekarang atau tekan Main.
library-switch-sub = Pergantian profil mengubah banyak file sekaligus, jadi menunggu keputusan Anda. Terapkan di sini, atau tekan Main untuk menerapkannya dan memulai game.
library-applied-sub = Deadlock ditutup pukul { $time } dan { $count } perubahan yang Anda buat selama game berjalan sudah diterapkan. Anda bisa mengurungkannya sampai perubahan Anda berikutnya.
library-undoing-sub = Anda mengurungkan { $count } perubahan yang diterapkan pukul { $time }, dan Deadlock berjalan lagi. Pengurungan ini diterapkan saat Anda menutup game.
library-group-enable = Aktifkan · { $count }
library-group-disable = Nonaktifkan · { $count }
library-group-order = Urutan · { $count }
library-group-variant = Varian · { $count }
library-group-version = Versi · { $count }
library-group-switch = Pergantian profil · { $count }
library-group-undo = Mengurungkan { $count } perubahan yang diterapkan pukul { $time }
library-change-on = Nonaktif → aktif
library-change-off = Aktif → nonaktif
library-change-above = Dipindah ke atas { $name }
library-change-above-wins = Dipindah ke atas { $name } dan sekarang menang dalam konflik mereka
library-change-below = Dipindah ke bawah { $name }
library-switch-what-happens = { $on } mod diaktifkan · { $off } dinonaktifkan
library-what-happens = Yang terjadi di folder game
library-folder-summary = { $added } file ditambahkan · { $removed } dihapus · { $renumbered } dinomori ulang

## Foreign files
library-foreign-title = File lain di folder mod
library-foreign-note = deadloader tidak menambahkan file ini dan membiarkannya kecuali Anda memilih lain.
library-collapse = Ciutkan
library-expand = Bentangkan
library-take = Tambahkan ke pustaka
library-leave = Biarkan apa adanya
library-left = Dibiarkan apa adanya
library-foreign-open = Buka folder berisi { $name }
library-foreign-vpk = VPK, { $count } file
library-foreign-vpk-hero = VPK, { $count } file, sepertinya skin untuk { $hero }
library-foreign-unreadable = File mod yang tidak bisa dibaca deadloader
library-foreign-replaced = File yang menggantikan file yang ditambahkan deadloader
library-foreign-dmm = File pengaturan milik Deadlock Mod Manager
library-foreign-other = File yang bukan mod
library-foreign-folder = Folder, { $count } file, tanpa mod
library-foreign-meta = { $size } · ditambahkan { $date }
library-taken = { $name } sekarang ada di pustaka Anda

## D11
library-d11-title = Tambahkan { $name } ke pustaka Anda?
library-d11-lead = deadloader akan:
library-d11-step-copy = menyalinnya ke pustaka sebagai mod lokal ({ $size }),
library-d11-step-replace = mengganti file di folder game dengan salinan tertautnya sendiri,
library-d11-step-enable = mengaktifkannya di profil { $profile } di akhir daftar.
library-d11-name = Nama di pustaka
library-d11-hint = Pustaka menyimpan salinan persis dari file aslinya.
library-d11-suggested = { $file } (skin { $hero })

## D10
library-d10-title = Program lain mengubah gameinfo.gi
library-d10-what = Program lain, sering kali Deadlock Mod Manager, mengubah gameinfo.gi. deadloader tidak menimpa perubahan program lain, jadi mod Anda tidak akan dimuat sampai file itu dipulihkan.
library-d10-do = Biarkan Steam memulihkan file aslinya (Verifikasi file game). Setelah itu deadloader menambahkan barisnya dan memberi tahu Anda.
library-d10-diff = Tampilkan perbedaan
library-d10-expected = Diharapkan (asli + baris deadloader)
library-d10-found = Ditemukan sekarang
library-d10-diff-note = Disorot: baris yang ditambahkan deadloader, dan baris yang ditambahkan program lain.
library-d10-help = File apa ini?
library-d10-help-text = gameinfo.gi memberi tahu Deadlock folder mana yang dimuat. Pengelola mod menambahkan beberapa baris agar game memuat mod dari folder mod. Pembaruan game mengatur ulang file ini. deadloader memperbaikinya sendiri jika file masih asli.
library-d10-wait-title = Steam sedang memverifikasi file Deadlock
library-d10-wait-text = Setelah Steam selesai, kembali ke deadloader. deadloader memeriksa file itu lagi dengan sendirinya. Anda juga bisa memeriksa sekarang.
library-d10-fixed = gameinfo.gi sudah diatur. Mod dimuat lagi
library-d10-fixed-text = Steam memulihkan file asli dan deadloader menambahkan barisnya. Detail di Aktivitas → File.
library-open-file = Buka file
library-not-now = Jangan sekarang
library-verify-steam = Verifikasi file game di Steam
library-check-again = Periksa lagi
library-show-differences = Tampilkan perbedaan

## D5
library-update = Perbarui
library-update-on-gb = Ada versi lebih baru di GameBanana.
library-later = Nanti
library-d5-title = Perbarui { $name }?
library-d5-installed = Terpasang
library-d5-new = Baru di GameBanana
library-d5-downloaded = Diunduh
library-d5-arrived = Di pustaka, belum aktif
library-d5-new-meta = Diperbarui { $date } · { $size } untuk diunduh
library-d5-download = { $size } untuk diunduh
library-d5-changed = Versi baru punya kumpulan file yang berbeda. deadloader mencocokkannya seperti ini:
library-d5-same = File ini diganti dengan versi barunya:
library-d5-map-text = deadloader tidak bisa menentukan file baru mana yang menggantikan setiap file. Pilih file baru untuk masing-masing, atau pertahankan yang lama.
library-d5-map-label = Pencocokan file
library-d5-col-old = File terpasang
library-d5-col-new = File baru
library-d5-pick = File baru untuk { $file }
library-d5-choose = Pilih…
library-d5-keep = Pertahankan file lama
library-d5-tag-replaces = Menggantikan
library-d5-tag-same = Nama sama
library-d5-tag-new = Baru · di halaman mod
library-d5-profiles = { $new } menjadi aktif di setiap profil yang memakai { $old }. { $old } tetap ada di pustaka, jadi Anda bisa kembali lewat detail mod.
library-d5-install = Pasang pembaruan
library-d5-confirm-map = Gunakan file ini
library-update-downloading = Pembaruan { $name } sedang diunduh. Pembaruan dipasang saat tiba.
library-updated = { $name } diperbarui
library-updated-text = Aktif di setiap profil yang memakai versi lama. Versi lama tetap disimpan, dan Anda bisa kembali lewat detail mod.
library-update-already = Pembaruan ini sudah terpasang

## N12: the changes applied when Deadlock was closed, each in a few words
library-n12-on = { $name } aktif
library-n12-off = { $name } nonaktif
library-n12-above = { $name } dipindah ke atas { $other }
library-n12-below = { $name } dipindah ke bawah { $other }
library-n12-switched = { $name } beralih ke { $to }
library-n12-files = { $name }: file berubah

## S9: the file list of a pending apply
library-show-file-list = Tampilkan daftar file
library-hide-file-list = Sembunyikan daftar file
library-file-list = File di folder game
library-files-added = Ditambahkan · { $count }
library-files-removed = Dihapus · { $count }
library-files-renumbered = Dinomori ulang · { $count }
