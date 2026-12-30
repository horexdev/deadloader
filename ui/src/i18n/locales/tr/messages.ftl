## Notifications

n1 = Deadlock güncellendi. Modlar yeniden etkin
    .why = Her oyun güncellemesi modları kapatır. deadloader onları yeniden açtı.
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
           *[other] { "" }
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
            [steam] Steam bu bilgisayarda yüklü olmayabilir.
           *[other] Steam veya Deadlock yüklü değil ya da oyun klasörü taşınmış.
        }
    .todo =
        { $reason ->
            [steam] Steam’i kendiniz açın ve oradan devam edin.
           *[other] Oyun klasörünü kendiniz seçin.
        }
e3 = Başka bir program, oyunun gameinfo.gi dosyasını değiştirdi.
    .why = Dosya eski hâline dönene kadar modlarınız yüklenmez. Bu dosyayı çoğu zaman Deadlock Mod Manager değiştirir.
    .todo = Steam’de oyun dosyalarını doğrulayın. Gerisini deadloader halleder.
e4 = Katalog gösterilemiyor.
    .why = Kütüphaneniz ve profilleriniz çalışmaya devam ediyor.
    .todo = deadloader için güncelleme olup olmadığına bakın veya daha sonra yeniden deneyin.
e5 = GameBanana şu anda sorun yaşıyor.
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
        [local_mode] Yerel mod açık, bu yüzden deadloader internete bağlanmıyor.
        [download] Mod indirilemedi.
       *[other] deadloader bağlanamadı.
    }
    .todo =
        { $reason ->
            [local_mode] Mod indirmek için Ayarlar’da kataloğu açın.
           *[other] İnternet bağlantınızı kontrol edip yeniden deneyin.
        }
e7 = İndirilen dosya bozuk.
    .todo = Dosyayı yeniden indirin.
e8 =
    { $reason ->
        [not_a_vpk] Mod dosyası bozuk.
       *[damaged] Arşiv ayıklanamıyor.
    }
    .why =
        { $reason ->
            [not_an_archive] Dosya bir ZIP, 7z veya RAR arşivi değil.
            [encrypted] Arşiv parolayla korunuyor.
            [unsupported] deadloader bu tür arşivleri açamıyor.
            [not_a_vpk] deadloader { $entry } dosyasını okuyamıyor.
           *[damaged] Arşiv bozuk görünüyor.
        }
    .todo =
        { $reason ->
            [encrypted] Arşivi kendiniz ayıklayın ve .vpk dosyasını “Bilgisayarınızdan ekle” ile ekleyin.
            [unsupported] Arşivi kendiniz ayıklayın ve .vpk dosyasını “Bilgisayarınızdan ekle” ile ekleyin.
           *[damaged] Bu modun başka bir dosyasını deneyin ya da yapımcısına haber verin.
        }
e9 =
    { $reason ->
        [ratio] Bu arşiv tehlikeli olabilir.
       *[other] Arşiv çok büyük.
    }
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
            [ratio] { $entry }, zararlı arşivlerde sık görülen biçimde paketlenmiş.
            [memory] { "" }
           *[other] { "" }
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
e11 = deadloader bu RAR arşivini ayıklayamıyor.
    .todo = 7-Zip’i (ücretsiz) yükleyip yeniden deneyin. İndirilen dosya saklanıyor.
e12 = Yeterli disk alanı yok.
    .why =
        { $reason ->
            [space] { $needed } gerekiyor, ancak yalnızca { $available } boş.
           *[full] Disk dolu.
        }
    .todo = Biraz yer açın veya Kütüphane’de eski mod sürümlerini silin, sonra yeniden deneyin.
e13 = Deadlock çalışırken değişiklikler uygulanamaz.
    .todo = Deadlock’u kapatın. deadloader değişiklikleri hemen ardından uygular.
e14 = Kütüphanedeki bir mod dosyası eksik veya bozuk.
    .todo = Modu silip yeniden yükleyin.
e15 = Bağlantı açılamadı.
    .why = Windows’ta varsayılan tarayıcı ayarlanmamış.
    .todo = Bağlantıyı kopyalayıp kendiniz açın.
e16 =
    { $reason ->
        [bad_address] GameBanana çalışmayan bir adres verdi.
       *[not_listed]
            { $site ->
                [named] deadloader tanımadığı bir siteye bağlanmadı: { $host }.
               *[unnamed] deadloader tanımadığı bir siteye bağlanmadı.
            }
    }
    .todo =
        { $reason ->
            [bad_address] Daha sonra yeniden deneyin.
           *[not_listed] Bu siteye güveniyorsanız Ayarlar → Gelişmiş bölümünden izin verin.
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
           *[other] { "" }
        }
    .todo = Diğer programları kapatıp yeniden deneyin.
e19 = Görsel yüklenemedi.
    .todo = Daha sonra yeniden deneyin.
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
    .todo = Sonunda nokta olmayan ve \ / : * ? " < > | içermeyen başka bir ad seçin.
e23 =
    { $kind ->
        [settings] deadloader ayarlarınızı okuyamıyor.
        [manifest] deadloader kütüphanenizi okuyamıyor.
       *[other] deadloader kendi dosyasını okuyamıyor: { $file }.
    }
    .why =
        { $reason ->
            [newer] Dosya, deadloader’ın daha yeni bir sürümüyle kaydedilmiş.
           *[damaged] { $file } dosyası bozuk.
        }
    .todo =
        { $reason ->
            [newer] deadloader’ı güncelleyin.
           *[damaged]
                { $kind ->
                    [settings] Şimdilik varsayılan ayarlar kullanılıyor. Dosya olduğu gibi bırakılıyor.
                    [manifest] deadloader-data klasöründe manifest.json.bak dosyası varsa deadloader’ı kapatın, manifest.json dosyasını silin ve .bak dosyasının adını manifest.json yapın.
                   *[other] Yedeğiniz varsa dosyayı ondan geri yükleyin.
                }
        }
e24 = Dosya artık GameBanana’da yok.
    .why = Yazarı dosyayı kaldırdı veya değiştirdi.
    .todo = Başka bir dosya seçmek için mod sayfasını açın veya modun güncellemesi olup olmadığını kontrol edin.
e25 = GameBanana tarafında bir sorun oluştu.
    .todo = Daha sonra yeniden deneyin. Sorun devam ederse deadloader’ın GitHub sayfasında bildirin.
e26 = Bu kostümün kamerası onarılamadı.
    .todo = Daha yeni bir sürümü varsa modu güncelleyin ya da kapalı bırakın. Özgün dosya değişmedi.
e27 = Mod indirilemedi.
    .why = Bu dosya şu anda GameBanana’da kullanılamıyor.
    .todo = Daha sonra yeniden deneyin veya mod sayfasından başka bir dosya seçin.
internal = deadloader’da bir şeyler ters gitti.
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
