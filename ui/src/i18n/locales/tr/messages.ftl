## Notifications

n1 = Deadlock güncellendi. Modlar yeniden etkin
    .why = Güncelleme, mod satırlarını gameinfo.gi dosyasından kaldırdı. deadloader bunları yeniden ekledi.
n2 = { $name } yüklendi ve etkinleştirildi
n3 =
    { $count ->
        [one] { $count } mod güncellemesi mevcut
       *[other] { $count } mod güncellemesi mevcut
    }
n4 = Deadlock çalışıyor
    .why = Değişiklikleriniz oyunu kapattığınızda uygulanır.
    .pending =
        { $count ->
            [one] { $count } değişiklik bekliyor
           *[other] { $count } değişiklik bekliyor
        }
n5 =
    { $reason ->
        [completed] Yarıda kalan bir değişiklik tamamlandı
       *[undone] Yarıda kalan bir değişiklik geri alındı. Oyun klasörünüz eskisi gibi
    }
n6 =
    { $count ->
        [one] Mod klasöründeki { $count } dosyayı deadloader eklemedi
       *[other] Mod klasöründeki { $count } dosyayı deadloader eklemedi
    }
n7 =
    { $when ->
        [today] Çevrimdışı. Saat { $saved } itibarıyla kaydedilmiş katalog gösteriliyor
       *[earlier] Çevrimdışı. { $saved } tarihinde kaydedilmiş katalog gösteriliyor
    }
    .why = Yeniden çevrimiçi olduğunuzda indirmeler devam eder.
n8 =
    { $count ->
        [one] “{ $name }” profili uygulandı. { $count } mod etkinleştirildi
       *[other] “{ $name }” profili uygulandı. { $count } mod etkinleştirildi
    }
n9 = deadloader { $version } sürümü mevcut
n10 = Yerel mod açık
    .why = Katalog kapalı ve deadloader internete bağlanmıyor.
n11 = deadloader ve Deadlock farklı sürücülerde, bu yüzden modlar kopyalanıyor
    .why = Bu, diskte { $size } daha fazla yer kaplıyor.
n12 =
    { $count ->
        [one] Deadlock kapatıldı. { $count } değişiklik uygulandı
       *[other] Deadlock kapatıldı. { $count } değişiklik uygulandı
    }

## Errors: what happened, why, what to do

e1 = deadloader verilerini kaydedemiyor.
    .why =
        { $reason ->
            [access_denied] Windows, deadloader.exe’nin bulunduğu klasöre dosya kaydedilmesine izin vermiyor, örneğin Program Files içinde.
            [in_use] Başka bir program, çoğunlukla bir virüsten koruma yazılımı, deadloader’ın dosyalarından birini açık tutuyor.
           *[other] Windows, deadloader.exe’nin bulunduğu klasöre dosya kaydedemedi.
        }
    .todo =
        { $reason ->
            [in_use] Diğer programları kapatıp yeniden deneyin.
           *[other] deadloader klasörünü dosya kaydedebileceğiniz bir yere taşıyın, örneğin D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] Steam açılmadı.
       *[other] Deadlock bulunamadı.
    }
    .why =
        { $reason ->
            [steam] Steam yüklü değil ya da Windows, Steam bağlantılarını nasıl açacağını bilmiyor.
           *[other] Steam veya Deadlock yüklü değil ya da oyun klasörü taşınmış.
        }
    .todo =
        { $reason ->
            [steam] Steam’i kendiniz açın ve oradan devam edin.
           *[other] Oyun klasörünü kendiniz seçin.
        }
e3 = Başka bir program gameinfo.gi dosyasını değiştirdi.
    .why = Dosya orijinaliyle eşleşmiyor. Bunu çoğu zaman Deadlock Mod Manager yapar. deadloader başka bir programın değişikliklerinin üzerine yazmaz.
    .todo = Steam’de oyun dosyalarını doğrulayın. Ardından deadloader kendi satırlarını ekler.
e4 = Katalog kullanılamıyor.
    .why = GameBanana kataloğunun çalışma biçimini değiştirdi ve deadloader’ın bu sürümü onu okuyamıyor. Kütüphaneniz ve profilleriniz çalışmaya devam ediyor.
    .todo = deadloader için güncelleme olup olmadığını kontrol edin veya daha sonra yeniden deneyin.
e5 = GameBanana yoğun.
    .why =
        { $reason ->
            [rate_limited] Kısa sürede çok fazla istek gönderildi.
            [server] GameBanana sunucusu bir hata bildirdi.
            [not_working] GameBanana şu anda düzgün çalışmıyor.
           *[other] Çok fazla istek var veya sunucuda bir hata oluştu.
        }
    .todo =
        { $wait ->
            [seconds]
                { $retry_in_s ->
                    [one] deadloader { $retry_in_s } saniye sonra yeniden dener.
                   *[other] deadloader { $retry_in_s } saniye sonra yeniden dener.
                }
           *[later] deadloader birazdan yeniden dener.
        }
e6 =
    { $reason ->
        [gave_up] Mod indirilemedi.
       *[other] İndirme başarısız oldu.
    }
    .why =
        { $reason ->
            [local_mode] Yerel mod açık ve deadloader internete bağlanmıyor.
            [dns] İndirme sunucusunun adresi bulunamadı.
            [connect] deadloader indirme sunucusuna bağlanamadı.
            [tls] İndirme sunucusuyla güvenli bir bağlantı kurulamadı.
            [timeout] Sunucu çok geç yanıt verdi.
            [connection_lost] Bağlantı kesildi.
            [http_status] Sunucu bir hatayla yanıt verdi (HTTP { $status }).
            [gave_up] { "" }
           *[other] İndirme yarıda kesildi.
        }
    .todo =
        { $reason ->
            [local_mode] Mod indirmek için Ayarlar’da kataloğu açın.
            [gave_up] İnternet bağlantınızı kontrol edip yeniden deneyin.
           *[other] İndirme kaldığı yerden devam eder.
        }
e7 = İndirilen dosya bozuk.
    .why =
        { $reason ->
            [size] Boyutu, GameBanana’da belirtilenle eşleşmiyor.
           *[checksum] Sağlama toplamı, GameBanana’da belirtilenle eşleşmiyor.
        }
    .todo = Dosyayı yeniden indirin.
e8 = Arşiv ayıklanamıyor.
    .why =
        { $reason ->
            [not_an_archive] Dosya bir ZIP, 7z veya RAR arşivi değil. İndirme yarım kalmış olabilir.
            [damaged] Arşiv bozuk.
            [encrypted] Arşiv parolayla korunuyor.
            [unsupported] deadloader’ın okuyamadığı bir sıkıştırma yöntemi kullanıyor.
            [not_a_vpk] { $entry } geçerli bir .vpk dosyası değil.
           *[other] Arşiv bozuk veya desteklenmeyen bir biçimde.
        }
    .todo = Bu modun başka bir dosyasını deneyin ya da sorunu modun yapımcısına bildirin.
e9 = Arşiv güvenle ayıklanamayacak kadar büyük.
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] Ayıklandığında { $unpacked } olacak. Sınır { $limit }.
                   *[no] Ayıklandığında { $limit } sınırını aşıyor.
                }
            [too_many_files]
                { $found ->
                    [one] { $found } mod dosyası içeriyor. Sınır { $limit }.
                   *[other] { $found } mod dosyası içeriyor. Sınır { $limit }.
                }
            [ratio] { $entry }, kötü amaçlı arşivlerde sık görüldüğü gibi { $limit } kattan fazla sıkıştırılmış.
            [memory] Ayıklamak için { $needed } bellek gerekiyor. Sınır { $limit }.
           *[other] Arşivler için belirlenen güvenlik sınırlarından birini aşıyor.
        }
    .todo =
        { $reason ->
            [memory] Bu modun başka bir dosyasını deneyin.
            [ratio] Yalnızca nereden geldiğine güveniyorsanız yükleyin. Sonra sınırı Ayarlar → Gelişmiş bölümünden yükseltin.
           *[other] Arşive güveniyorsanız Ayarlar → İndirmeler bölümünden sınırı yükseltin.
        }
e10 = Bu arşivde mod dosyası yok.
    .why =
        { $listing ->
            [files] İçinde hiç .vpk dosyası yok, yalnızca şunlar var: { $contents }.
           *[empty] Arşiv boş.
        }
    .todo = Bu modun başka bir dosyasını deneyin. deadloader yalnızca .vpk mod dosyalarını yükler.
e11 = Bu bilgisayarda RAR arşivleri ayıklanamıyor.
    .why = Windows’un yerleşik aracı bu RAR dosyasını okuyamıyor; 7-Zip ve WinRAR da bulunamadı.
    .todo = 7-Zip’i (ücretsiz) yükleyip yeniden deneyin. İndirilen dosya saklanıyor.
e12 = Yeterli disk alanı yok.
    .why =
        { $reason ->
            [space] { $needed } gerekiyor, ancak yalnızca { $available } boş.
           *[full] Disk dolu.
        }
    .todo = Biraz yer açın veya Kütüphane’de eski mod sürümlerini silin, sonra yeniden deneyin.
e13 = Deadlock çalışırken değişiklikler uygulanamaz.
    .why = Oyun çalıştığı sürece Windows oyunun dosyalarını kilitler.
    .todo = Deadlock’u kapatın. deadloader değişiklikleri hemen ardından uygular.
e14 = Kütüphanedeki bir mod dosyası eksik veya bozuk.
    .why = Dosya deadloader dışında değiştirilmiş ya da silinmiş.
    .todo = Modu silip yeniden yükleyin.
e15 = Bağlantı açılamadı.
    .why = Windows’ta varsayılan tarayıcı ayarlanmamış.
    .todo = Bağlantıyı kopyalayıp kendiniz açın.
e16 = İstek engellendi.
    .why =
        { $reason ->
            [not_https] Sunucu HTTPS kullanmayan bir adrese yönlendirdi. deadloader bu tür yönlendirmeleri izlemez.
            [bad_redirect] Sunucu, deadloader’ın izleyemeyeceği bir yönlendirme gönderdi.
            [too_many_redirects] Sunucu çok fazla kez yönlendirdi.
           *[not_listed] { $host } izin verilen sunucular listesinde yok, bu yüzden deadloader ona bağlanmadı.
        }
    .todo =
        { $reason ->
            [not_listed] Bu sunucuya güveniyorsanız Ayarlar → Gelişmiş bölümünden izin verin. Güvenmiyorsanız bu uyarıyı yok sayabilirsiniz.
           *[not_https] Daha sonra yeniden deneyin.
        }
e17 = Profil içe aktarılamadı.
    .why =
        { $reason ->
            [newer] Daha yeni bir deadloader sürümüyle oluşturulmuş.
            [unreadable] Dosya okunamıyor. Taşınmış, silinmiş ya da başka bir program tarafından açılmış olabilir.
           *[not_a_profile] Bu dosya bir deadloader profili değil.
        }
    .todo =
        { $reason ->
            [newer] deadloader’ı güncelleyip profili yeniden içe aktarın.
            [unreadable] Dosyanın hâlâ yerinde olduğundan ve başka bir programda açık olmadığından emin olup yeniden deneyin.
           *[not_a_profile] Doğru dosyayı seçtiğinizden emin olun.
        }
e18 = Oyun klasöründeki dosyalar değiştirilemedi.
    .why =
        { $reason ->
            [access_denied] Windows oyun klasörüne erişimi reddetti.
            [in_use] Bir dosya başka bir program tarafından kullanılıyor; örneğin bir virüsten koruma yazılımı veya başka bir mod yöneticisi.
           *[other] Windows dosyaları değiştiremedi.
        }
    .todo = Diğer programları kapatıp yeniden deneyin.
e19 = Görsel yüklenemedi.
    .why =
        { $reason ->
            [no_response] Sunucu yanıt vermedi.
            [not_an_image] Dosya bir görsel değil.
            [too_large] Görsel çok büyük.
           *[other] Sunucu kullanılabilir bir görsel göndermedi.
        }
    .todo = Yer tutucu yerinde kalır. Yeniden deneyebilirsiniz.
e20 = Çok fazla mod etkin.
    .why =
        { $free ->
            [one] Oyun { $free } mod dosyası daha yükleyebilir. Bu profilin { $wanted } dosyaya ihtiyacı var.
           *[other] Oyun { $free } mod dosyası daha yükleyebilir. Bu profilin { $wanted } dosyaya ihtiyacı var.
        }
    .todo = Bazı modları devre dışı bırakın veya daha az eklenti seçin.
e21 = “{ $name }” adında bir profil zaten var.
    .why = Büyük ve küçük harf fark etmez, yani “Main” ve “main” aynı addır.
    .todo = Başka bir ad seçin.
e22 = “{ $name }” profil adı olarak kullanılamaz.
    .why = Windows bunu dosya adı olarak kabul etmez. Örnekler: CON, sonda nokta veya \ / : * ? " < > | karakterlerinden herhangi biri.
    .todo = Başka bir ad seçin.
e23 = deadloader kendi dosyasını okuyamıyor: { $file }.
    .why =
        { $reason ->
            [damaged_at] Dosya bozuk (satır { $line }, sütun { $column }).
            [damaged] Dosya bozuk.
            [newer] Daha yeni bir deadloader sürümüyle oluşturulmuş.
           *[invalid] İçeriği deadloader’ın beklediği gibi değil.
        }
    .todo =
        { $kind ->
            [settings] Şimdilik varsayılan ayarlar kullanılıyor. Dosya olduğu gibi bırakılıyor.
            [manifest] manifest.json.bak dosyasını geri yükleyin veya deadloader’ı güncelleyin.
           *[other] Dosyayı bir yedekten geri yükleyin veya deadloader’ı güncelleyin.
        }
e24 = Dosya artık GameBanana’da yok.
    .why = Yazarı dosyayı kaldırdı veya değiştirdi.
    .todo = Başka bir dosya seçmek için mod sayfasını açın veya modun güncellemesi olup olmadığını kontrol edin.
e25 = GameBanana isteği reddetti.
    .why = Sunucu { $status } koduyla yanıt verdi. Bu genellikle geçicidir.
    .todo = Daha sonra yeniden deneyin. Sorun devam ederse deadloader’ın GitHub sayfasında bildirin.
e26 = Bu kostümün kamerası onarılamadı.
    .why =
        { $reason ->
            [unsupported] Kahraman modeli, deadloader’ın yeniden yazamadığı bir biçimde kaydedilmiş; hiçbir şey değiştirilmedi.
            [nothing] deadloader dosyada eski kameralı bir kahraman modeli bulamadı.
            [unreadable] Kitaplıktaki dosya okunamadı.
           *[not_repaired] Düzeltilmiş kopyada kamera hâlâ eskiydi, bu yüzden deadloader onu sildi.
        }
    .todo = Yazarının daha yeni bir sürümü varsa modu güncelleyin ya da kapalı bırakın. Özgün dosya değiştirilmedi.
e27 = Mod indirilemedi.
    .why = Bu dosya şu anda GameBanana’da kullanılamıyor.
    .todo = Daha sonra yeniden deneyin veya mod sayfasından başka bir dosya seçin.
internal = deadloader’ın içinde bir şeyler ters gitti.
    .why = Bu, deadloader’daki bir hata. Siz yanlış bir şey yapmadınız.
    .todo = Yeniden deneyin. Sorun sürerse bildirin ve Ayrıntılar’daki günlük kaydını ekleyin.

## Buttons named in the texts above

action-retry = Yeniden dene
action-open-release-page = Sürüm sayfasını aç

## Shared pieces

log-entry = Günlük kaydı { $id }
list-more = { $count } tane daha

## Sizes, labelled like Windows Explorer labels them

size-bytes =
    { $count ->
        [one] { $count } bayt
       *[other] { $count } bayt
    }
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
