# The Library's pending changes (S9), foreign files (F9, D11), gameinfo.gi (D10) and updates (D5).
library-close = Закрити
library-apply = Застосувати
library-apply-profile = Застосувати «{ $name }»
library-discard-all = Скасувати всі
library-discarded = Зміни скасовано
library-bring-back = Повернути
library-keep = Залишити «{ $name }»
library-keep-applied = Залишити застосовані зміни
library-undo-this = Скасувати цю зміну
library-undo-all = Скасувати всі
library-close-to-apply = Закрийте Deadlock, щоб застосувати зміни
library-play-applies = «Грати» теж застосує його
library-applied-title = Зміни застосовано
library-nothing-pending = Нічого не очікує
library-all-in-game = Усе з профілю «{ $name }» уже в грі.
library-running-sub = Deadlock запущено, тому Windows блокує його файли. Ці зміни застосуються, коли ви закриєте гру.
library-waiting-sub = Цих змін ще немає в теці гри. Застосуйте їх зараз або натисніть «Грати».
library-switch-sub = Перемикання профілю змінює одразу багато файлів, тому воно чекає на вас. Застосуйте його тут або натисніть «Грати», щоб застосувати його й запустити гру.
library-applied-sub = Deadlock закрито о { $time }, і зміни, зроблені під час гри ({ $count }), застосовано. Їх можна скасувати до наступної зміни.
library-undoing-sub = Ви скасували зміни, застосовані о { $time } ({ $count }), а Deadlock знову запущено. Скасування застосується, коли ви закриєте гру.
library-group-enable = Увімкнути · { $count }
library-group-disable = Вимкнути · { $count }
library-group-order = Порядок · { $count }
library-group-variant = Варіант · { $count }
library-group-version = Версія · { $count }
library-group-switch = Зміна профілю · { $count }
library-group-undo = Скасування змін, застосованих о { $time } ({ $count })
library-change-on = Вимк. → увімк.
library-change-off = Увімк. → вимк.
library-change-above = Переміщено над { $name }
library-change-above-wins = Переміщено над { $name } і тепер перемагає в їхньому конфлікті
library-change-below = Переміщено під { $name }
library-switch-what-happens = Увімкнеться модів: { $on } · вимкнеться: { $off }
library-what-happens = Що станеться в теці гри
library-folder-summary = Файлів додасться: { $added } · видалиться: { $removed } · змінить номер: { $renumbered }

## Foreign files
library-foreign-title = Інші файли в теці модів
library-foreign-note = Їх додав не deadloader, і він їх не чіпає, доки ви не вирішите інакше.
library-collapse = Згорнути
library-expand = Розгорнути
library-take = Додати до бібліотеки
library-leave = Залишити як є
library-left = Залишено як є
library-foreign-open = Відкрити теку з { $name }
library-foreign-vpk = VPK, файлів: { $count }
library-foreign-vpk-hero = VPK, файлів: { $count }, схоже на скін для { $hero }
library-foreign-unreadable = Файл мода, який deadloader не може прочитати
library-foreign-replaced = Файл, що замінив файл від deadloader
library-foreign-dmm = Файл налаштувань Deadlock Mod Manager
library-foreign-other = Файл, який не є модом
library-foreign-folder = Тека, файлів: { $count }, модів немає
library-foreign-meta = { $size } · додано { $date }
library-taken = { $name } тепер у вашій бібліотеці

## D11
library-d11-title = Додати { $name } до вашої бібліотеки?
library-d11-lead = deadloader:
library-d11-step-copy = скопіює його до бібліотеки як локальний мод ({ $size }),
library-d11-step-replace = замінить файл у теці гри своєю пов’язаною копією,
library-d11-step-enable = увімкне його в профілі «{ $profile }» наприкінці списку.
library-d11-name = Назва в бібліотеці
library-d11-hint = У бібліотеці зберігається точна копія вихідного файла.
library-d11-suggested = { $file } (скін { $hero })

## D10
library-d10-title = Інша програма змінила gameinfo.gi
library-d10-what = Інша програма, часто Deadlock Mod Manager, змінила gameinfo.gi. deadloader не перезаписує зміни інших програм, тому ваші моди не завантажаться, доки файл не буде відновлено.
library-d10-do = Нехай Steam відновить вихідний файл (перевірка файлів гри). Потім deadloader додасть свої рядки і повідомить вас.
library-d10-diff = Показати відмінності
library-d10-expected = Очікується (оригінал + рядки deadloader)
library-d10-found = Зараз у файлі
library-d10-diff-note = Виділено рядки, які додає deadloader, і рядки, додані іншою програмою.
library-d10-help = Що це за файл?
library-d10-help-text = gameinfo.gi повідомляє Deadlock, які теки завантажувати. Менеджери модів додають кілька рядків, щоб гра завантажувала моди з теки модів. Оновлення гри скидають файл. deadloader виправляє це сам, коли файл у вихідному вигляді.
library-d10-wait-title = Steam перевіряє файли Deadlock
library-d10-wait-text = Коли Steam завершить, поверніться до deadloader. Він сам перевірить файл знову. Можна перевірити й зараз.
library-d10-fixed = gameinfo.gi налаштовано. Моди знову завантажуються
library-d10-fixed-text = Steam відновив вихідний файл, і deadloader додав свої рядки. Подробиці — в «Активність → Файли».
library-open-file = Відкрити файл
library-not-now = Не зараз
library-verify-steam = Перевірити файли гри в Steam
library-check-again = Перевірити знову
library-show-differences = Показати відмінності

## D5
library-update = Оновити
library-update-on-gb = На GameBanana є новіша версія.
library-later = Пізніше
library-d5-title = Оновити { $name }?
library-d5-installed = Установлено
library-d5-new = Нове на GameBanana
library-d5-downloaded = Завантажено
library-d5-arrived = У бібліотеці, ще не активне
library-d5-new-meta = Оновлено { $date } · завантажити { $size }
library-d5-download = Завантажити { $size }
library-d5-changed = У новій версії інший набір файлів. deadloader зіставив їх так:
library-d5-same = Ці файли буде замінено новими версіями:
library-d5-map-text = deadloader не зміг визначити для кожного файла, який новий його замінює. Виберіть новий файл для кожного або залиште старий.
library-d5-map-label = Зіставлення файлів
library-d5-col-old = Установлений файл
library-d5-col-new = Новий файл
library-d5-pick = Новий файл для { $file }
library-d5-choose = Виберіть…
library-d5-keep = Залишити старий файл
library-d5-tag-replaces = Замінює
library-d5-tag-same = Та сама назва
library-d5-tag-new = Новий · на сторінці мода
library-d5-profiles = { $new } стане активною в усіх профілях, де використовується { $old }. { $old } залишиться в бібліотеці — повернутися можна у відомостях про мод.
library-d5-install = Установити оновлення
library-d5-confirm-map = Використати ці файли
library-update-downloading = Оновлення { $name } завантажується. Його буде встановлено, коли воно надійде.
library-updated = { $name } оновлено
library-updated-text = Активний в усіх профілях, де була стара версія. Стару версію збережено, і повернутися до неї можна у відомостях про мод.
library-update-already = Це оновлення вже установлено

## N12: the changes applied when Deadlock was closed, each in a few words
library-n12-on = { $name }: увімкнено
library-n12-off = { $name }: вимкнено
library-n12-above = { $name }: переміщено над { $other }
library-n12-below = { $name }: переміщено під { $other }
library-n12-switched = { $name }: перемкнено на { $to }
library-n12-files = { $name }: файли змінено

## S9: the file list of a pending apply
library-show-file-list = Показати список файлів
library-hide-file-list = Сховати список файлів
library-file-list = Файли в теці гри
library-files-added = Додадуться · { $count }
library-files-removed = Видаляться · { $count }
library-files-renumbered = Змінять номер · { $count }
