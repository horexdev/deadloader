# The first-run wizard (S1), the re-shown notice, the catalog's network step (F13) and E1 "no write permission".
wizard-progress = Хід налаштування
wizard-caption-setup = Перше налаштування
wizard-caption-changed = Оновлене повідомлення
wizard-caption-catalog = Увімкнення каталогу
wizard-caption-review = Повідомлення першого запуску
wizard-language = Мова
wizard-step-welcome = Вітання
wizard-step-risks = Ризики
wizard-step-network = Мережа
wizard-step-privacy = Приватність
wizard-step-updates = Оновлення
wizard-step-setup = Налаштування
wizard-step-of = Крок { $n } з 6
wizard-changed-of =
    { $count ->
        [one] { $count } змінений крок
        [few] { $count } змінені кроки
       *[other] { $count } змінених кроків
    }
wizard-meta-changed = Змінено
wizard-meta-kept = Без змін
wizard-back = Назад
wizard-next = Далі
wizard-finish = Завершити налаштування
wizard-continue = Продовжити
wizard-close = Закрити
wizard-cancel = Скасувати
wizard-to-catalog = Далі відкриється каталог.
wizard-to-library = Далі відкриється бібліотека (локальний режим).

# Step 1
wizard-s1-title = Вітаємо в deadloader
wizard-s1-lead = deadloader встановлює моди для Deadlock з GameBanana або з вашого ПК й показує кожну зміну, яку робить.
wizard-f1a = Він кладе файли модів у теку модів і додає три рядки в
wizard-f1b = (файл гри, який каже Deadlock завантажувати моди).
wizard-f2 = Кнопка «Відкотити» в налаштуваннях прибирає з гри файли й рядки deadloader.
wizard-f3a = Усі його дані зберігаються в папці
wizard-f3b = поруч із
wizard-f3c = .
wizard-f4 = deadloader не пов’язаний із Valve чи GameBanana.
wizard-f5 = Вільна програма за ліцензією GPL-3, без жодних гарантій.
wizard-licence = Ліцензія (GPL-3)
wizard-source = Вихідний код

# Step 2
wizard-s2-title = Моди — на ваш власний ризик
wizard-r1 = У Valve немає офіційних правил щодо модів у Deadlock. Користуватися модами чи ні — ваше рішення і ваш ризик.
wizard-r2 = Оновлення гри можуть ламати моди. deadloader знову налаштовується після оновлення, але мод може не працювати, доки автор його не оновить.
wizard-r3 = Моди створюють інші люди за власними ліцензіями. deadloader не може ручатися за їхній вміст. Для кожного файлу він показує результат антивірусної перевірки GameBanana.
wizard-agree = Я розумію, що deadloader змінює файли гри і що я використовую моди на власний ризик.
wizard-agree-note = Так ви підтверджуєте кроки 1 і 2. Без цього продовжити не можна.
wizard-agree-error = Поставте цю позначку, щоб продовжити.
wizard-agree-reason = Спершу поставте позначку.

# Step 3
wizard-s3-title = Мережа і GameBanana
wizard-s3-lead = Каталог працює через неофіційний API GameBanana. Він звертається до цих хостів:
wizard-hosts = Адреси
wizard-host-api = каталог і сторінки модів
wizard-host-images = мініатюри й галерея
wizard-host-files = завантаження
wizard-host-cache = завантаження (files.gamebanana.com перенаправляє туди)
wizard-host-new = Новий
wizard-s3-images = Зображення з інших адрес в описах модів завантажуються лише тоді, коли ви дозволите кожну адресу. Кожен запит видно в розділі
wizard-s3-images-end = .
wizard-activity = Активність
wizard-s3-tos = Користуватися каталогом — означає користуватися GameBanana: діють їхні умови використання, а GameBanana вимагає, щоб користувачеві було щонайменше 13 років.
wizard-tos = Умови використання GameBanana
wizard-choice = Як ви хочете почати?
wizard-use-catalog = Використовувати каталог
wizard-use-catalog-text = Шукати й встановлювати моди з GameBanana. deadloader підключається до хостів вище.
wizard-local = Не зараз (локальний режим)
wizard-local-text = deadloader не виходить у мережу, а моди ви додаєте зі свого ПК. Каталог можна ввімкнути пізніше в налаштуваннях.
wizard-choice-error = Виберіть один із двох варіантів.
wizard-choice-reason = Спершу виберіть варіант.
wizard-last-time = Ваш попередній вибір
wizard-changed-title = Що змінилося ({ $date })
wizard-changed-foot = Інші кроки ви підтвердили { $date }. Вони не змінилися.

# Step 4
wizard-s4-title = Ваша приватність
wizard-p1 = Ні облікового запису, ні телеметрії. deadloader надсилає запити з попереднього кроку, а також перевірку оновлень, якщо ви ввімкнете її на наступному.
wizard-p1-local = Ні облікового запису, ні телеметрії. Ви вибрали локальний режим, тож deadloader не виходить у мережу.
wizard-p2a = Журнали залишаються на цьому ПК, у папці
wizard-p2b = — і приховують ваше ім’я користувача Windows:
wizard-p3 = Вікно використовує Microsoft WebView2, який входить до Windows і оновлюється через Windows. deadloader вимикає його онлайн-функції.
wizard-p4 = Що зробив deadloader, завжди можна переглянути в розділі
wizard-p4-end = .

# Step 5
wizard-s5-title = Оновлення deadloader
wizard-u1 = Під час запуску deadloader може перевіряти на GitHub, чи немає новішої версії.
wizard-updates-label = Перевіряти на GitHub нові версії deadloader під час запуску
wizard-updates-on = Увімк.
wizard-updates-off = Вимк. (типово)
wizard-updates-na = Недоступно в локальному режимі
wizard-u2a = Якщо ввімкнено, deadloader під час кожного запуску робить один запит до
wizard-u2b = і повідомляє, якщо вийшла нова версія.
wizard-u3 = Оновлення виконується вручну: завантажте нову версію з GitHub самі. deadloader не замінює власні файли.
wizard-u4 = Недоступно в локальному режимі, де deadloader не виходить у мережу. Щоб користуватися цим, увімкніть каталог у налаштуваннях.
wizard-u5 = Це можна змінити пізніше в розділі Налаштування → Загальні.

# Step 6
wizard-s6-title = Налаштування
wizard-s6-lead = deadloader пошукав Deadlock і дещо перевірив. Поки нічого не змінено. Усе це можна змінити пізніше в налаштуваннях.
wizard-checking = Перевірка…
wizard-topic-game = Гра
wizard-topic-exe = Де лежить deadloader
wizard-topic-disk = Місце на диску
wizard-topic-foreign = Тека модів
wizard-topic-gameinfo = Файл гри для модів
wizard-game-found = Deadlock знайдено
wizard-game-chosen = Папку вибрано
wizard-change = Змінити…
wizard-game-missing = Deadlock не знайдено
wizard-game-missing-text = Steam або Deadlock не встановлено, або теку гри перемістили. Виберіть теку гри зараз або пізніше в розділі Налаштування → Гра.
wizard-browse = Огляд…
wizard-browse-title = Виберіть теку гри
wizard-help = Довідка
wizard-help-a = У Steam: клацніть правою кнопкою на Deadlock → Керувати → Переглянути локальні файли. Виберіть цю теку. Зазвичай її шлях закінчується на
wizard-help-b = .
wizard-exe-ok = У постійній папці
wizard-exe-downloads = deadloader лежить у папці «Завантаження»
wizard-exe-desktop = deadloader лежить на робочому столі
wizard-exe-warn-a = Його дані зберігаються поруч з exe, тож під час очищення буде видалено ваші бібліотеку й профілі. Закрийте deadloader, перенесіть усю теку в постійне місце, наприклад
wizard-exe-warn-b = , і запустіть його звідти.
wizard-open-folder = Відкрити папку
wizard-opened = Відкрито в Провіднику
wizard-linked = Моди пов’язуються посиланнями й не займають зайвого місця
wizard-linked-text = deadloader і Deadlock на одному диску ({ $drive }).
wizard-copied = Моди копіюватимуться
wizard-copied-text = deadloader на диску { $data }, а Deadlock на { $game }. Кожен увімкнений мод займе місце вдруге. У бібліотеці такі моди позначено як «Скопійовано».
wizard-learn-more = Докладніше
wizard-drives-more = Посилання дає грі брати файл із бібліотеки без другої копії. Windows пов’язує файли лише на одному диску. Якщо deadloader теж буде на { $game }, нічого не копіюватиметься.
wizard-foreign-none = Інших файлів у теці модів немає
wizard-foreign-none-text = У теці модів немає файлів від інших програм.
wizard-foreign-some =
    { $count ->
        [one] { $count } інший файл у теці модів
        [few] { $count } інші файли в теці модів
       *[other] { $count } інших файлів у теці модів
    }
wizard-foreign-some-text = Імовірно, їх додав інший менеджер модів або хтось уручну. deadloader залишить їх як є. Переглянути їх можна пізніше в бібліотеці.
wizard-show-files = Показати файли
wizard-hide-files = Сховати файли
wizard-from-dmm = Deadlock Mod Manager
wizard-gi-setup = Буде налаштовано
wizard-gi-setup-a = deadloader додасть три рядки у
wizard-gi-setup-b = під час першого застосування модів. Зараз нічого не змінюється.
wizard-gi-ours = Уже налаштовано
wizard-gi-ours-text = Рядки deadloader уже на місці.
wizard-gi-foreign = Змінено іншою програмою
wizard-gi-foreign-text = Файл не збігається з оригіналом. Часто так робить Deadlock Mod Manager. deadloader не перезаписує зміни інших програм і після налаштування пояснить, що робити.
wizard-what-is = Що це?
wizard-gi-more = — файл гри, який каже Deadlock, які теки завантажувати. Зазвичай це виправляє перевірка цілісності файлів гри в Steam. Після неї deadloader додасть свої рядки.

# E1
wizard-nw-title = deadloader не може зберегти свої дані.
wizard-nw-why-a = Windows не дозволяє зберігати файли в теці з
wizard-nw-why-b = (наприклад, у Program Files).
wizard-nw-path = Папка deadloader
wizard-nw-do = Що робити
wizard-nw-s1 = Закрийте deadloader.
wizard-nw-s2a = Перенесіть усю теку туди, де можна зберігати файли, наприклад
wizard-nw-s2b = . Не використовуйте Program Files.
wizard-nw-s3a = Запустіть
wizard-nw-s3b = з нового місця.
wizard-nw-why-folder = deadloader зберігає все поруч з exe. Нічого не розкидано по ПК, і видалення теки повністю видаляє deadloader.
wizard-nw-details = Подробиці
wizard-nw-copy = Скопіювати подробиці
wizard-nw-copied = Скопійовано
wizard-nw-no-log = Не записано в журнал, бо deadloader не може зберігати туди файли.
wizard-exit = Вийти
