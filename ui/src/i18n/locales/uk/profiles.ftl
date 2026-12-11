# Profiles (S5): the list, its dialogs (new, delete, game installation, D9), the import errors and the sidebar switcher.
profiles-title = Профілі
profiles-count =
    { $count ->
        [one] { $count } профіль
        [few] { $count } профілі
        [many] { $count } профілів
       *[other] { $count } профілю
    }
profiles-in-game = Зараз у грі: { $list }
profiles-in-game-item = «{ $name }» на { $drive }
profiles-in-game-none = Зараз у грі немає жодного профілю.
profiles-import = Імпорт…
profiles-import-title = Імпортувати профіль із файлу .json
profiles-import-dialog = Імпорт профілю
profiles-export-dialog = Експорт профілю
profiles-file-filter = Профілі deadloader
profiles-new = Новий профіль
profiles-selected = Вибраний
profiles-applied = Застосований
profiles-not-applied = Ще не застосований
profiles-selected-title = Профіль, який ви редагуєте в бібліотеці й з яким граєте
profiles-pending-title = «Застосувати» або «Грати» переносить його в теку гри
profiles-applied-title = Його файли зараз у теці гри на { $drive }
profiles-select = Вибрати
profiles-select-of = Вибрати «{ $name }»
profiles-more-of = Інші дії для «{ $name }»
profiles-rename = Перейменувати
profiles-duplicate = Дублювати
profiles-export = Експортувати у файл…
profiles-change-installation = Змінити теку гри…
profiles-delete-confirm = Видалити…
profiles-delete-last = deadloader потрібен хоча б один профіль.
profiles-name-label = Назва профілю
profiles-save = Зберегти
profiles-cancel = Скасувати
profiles-close-esc = Закрити (Esc)
profiles-rename-hint = Enter — зберегти · Esc — скасувати
profiles-name-empty = Введіть назву профілю.
profiles-mods =
    { $count ->
        [one] { $count } мод увімкнено
        [few] { $count } моди ввімкнено
        [many] { $count } модів увімкнено
       *[other] { $count } мода ввімкнено
    }
profiles-mods-none = Моди не ввімкнено
profiles-applied-when = Застосовано { $when }
profiles-last-applied = Востаннє застосовано { $when }
profiles-never-applied = Ще жодного разу не застосовано
profiles-just-now = щойно
profiles-preview-empty = Виберіть цей профіль, а потім увімкніть для нього моди в бібліотеці.
profiles-footnote = Профіль зберігає список увімкнених модів із їхнім порядком, варіантами й версіями. Вибір профілю нічого не завантажує й не видаляє. «Застосувати» змінює лише ті файли, що відрізняються.
profiles-copy-name = { $name } (копія)
profiles-copy-name-n = { $name } (копія { $number })
profiles-new-title = Новий профіль
profiles-start-with = Почати з
profiles-empty = Порожній
profiles-empty-hint = Моди не ввімкнено. Виберіть їх потім у бібліотеці.
profiles-copy-of = Копія «{ $name }»
profiles-copy-hint = { $mods }, з тим самим порядком, варіантами й версіями.
profiles-installation = Тека гри
profiles-installation-hint = Те саме, що в «{ $name }». Його можна змінити пізніше в меню профілю.
profiles-new-note = Створення профілю не вибирає й не застосовує його. Гра не змінюється.
profiles-create = Створити профіль
profiles-pending-what = Профіль «{ $name }» ще не в грі
profiles-pending-why-other = У теці гри на { $drive } досі «{ $other }». Застосуйте цей профіль зараз або натисніть «Грати», щоб застосувати його й запустити гру.
profiles-pending-why-empty = У теці гри на { $drive } зараз немає модів deadloader. Застосуйте цей профіль зараз або натисніть «Грати», щоб застосувати його й запустити гру.
profiles-keep = Залишити «{ $name }»
profiles-apply = Застосувати «{ $name }»
profiles-other-what = «{ $name }» використовує іншу теку гри
profiles-other-why = «Застосувати» й «Грати» використовують { $path }. У грі на { $drive } лишається «{ $other }».
profiles-other-why-empty = «Застосувати» й «Грати» використовують { $path }. Гра на { $drive } не змінюється.
profiles-delete-title = Видалити профіль «{ $name }»?
profiles-delete-applied =
    { $count ->
        [one] «{ $name }» зараз у грі. deadloader прибере його { $count } мод із теки гри:
        [few] «{ $name }» зараз у грі. deadloader прибере його { $count } моди з теки гри:
        [many] «{ $name }» зараз у грі. deadloader прибере його { $count } модів із теки гри:
       *[other] «{ $name }» зараз у грі. deadloader прибере його { $count } мода з теки гри:
    }
profiles-delete-applied-empty = «{ $name }» зараз у грі, але модів у ньому немає, тож тека гри не зміниться.
profiles-delete-stay = Моди лишаться в бібліотеці та в інших ваших профілях. Deadlock запускатиметься без модів, доки ви не застосуєте до цієї теки гри інший профіль.
profiles-delete-next = Вибраним стане «{ $name }». Його не буде застосовано, доки ви не натиснете «Застосувати» або «Грати».
profiles-delete-undoable = Це не можна скасувати. Щоб зберегти копію, спершу експортуйте профіль.
profiles-delete-not-applied = «{ $name }» зараз не у грі, тож тека гри не зміниться.
profiles-delete-undo-soon = Видалення можна скасувати протягом кількох секунд. Щоб зберегти копію, спершу експортуйте профіль.
profiles-export-first = Спершу експортувати
profiles-delete-profile = Видалити профіль
profiles-installation-title = Тека гри для «{ $name }»
profiles-installation-lead = Виберіть теку гри, до якої застосовується цей профіль.
profiles-used-by =
    { $count ->
        [one] використовує { $count } профіль
        [few] використовують { $count } профілі
        [many] використовують { $count } профілів
       *[other] використовують { $count } профілю
    }
profiles-used-by-none = не використовує жоден профіль
profiles-installation-applied = «{ $name }» зараз у грі на { $drive }. Його файли лишаться там, доки ви не застосуєте інший профіль на { $drive }.
profiles-installation-not-applied = Жодна тека гри не зміниться, доки ви не застосуєте «{ $name }».
profiles-manage-installations = Керувати теками гри в налаштуваннях
profiles-use-installation = Використати цю теку гри
profiles-d9-title =
    { $count ->
        [one] { $count } мода з «{ $name }» немає у вашій бібліотеці
        [few] { $count } модів з «{ $name }» немає у вашій бібліотеці
        [many] { $count } модів з «{ $name }» немає у вашій бібліотеці
       *[other] { $count } мода з «{ $name }» немає у вашій бібліотеці
    }
profiles-d9-file = У файлі
profiles-d9-lead = модів: { $listed }. У вашій бібліотеці вже є { $present }. Цих ({ $count }) немає:
profiles-d9-list = Відсутні моди
profiles-d9-from-gamebanana = з GameBanana: { $count }
profiles-d9-local-count = локальних: { $count }
profiles-gamebanana = GameBanana
profiles-can-download = Можна завантажити
profiles-local-mod = Локальний мод
profiles-cant-download = Не можна завантажити
profiles-local-why = Його додано на іншому ПК, тому його немає на GameBanana. Попросіть файл у того, хто поділився профілем.
profiles-d9-local-mode = Каталог вимкнено (локальний режим), тож deadloader не може завантажувати моди. Імпортуйте без них і додайте їх з вашого ПК або ввімкніть каталог у налаштуваннях.
profiles-d9-after = У будь-якому разі «{ $name }» стане вибраним профілем, але не застосується. Тека гри зміниться, лише коли ви натиснете «Застосувати» або «Грати».
profiles-import-without = Імпортувати без них
profiles-download-missing = Завантажити відсутні ({ $count })
profiles-turned-off =
    { $count ->
        [one] { $count } мод вимкнено
        [few] { $count } моди вимкнено
        [many] { $count } модів вимкнено
       *[other] { $count } мода вимкнено
    }
profiles-turned-on =
    { $count ->
        [one] { $count } мод увімкнено
        [few] { $count } моди ввімкнено
        [many] { $count } модів увімкнено
       *[other] { $count } мода ввімкнено
    }
profiles-differ = Змінено лише файли, що відрізняються.
profiles-same = Ті самі моди вже були в грі. Перевірено лише порядок і варіанти.
profiles-deleted = Профіль «{ $name }» видалено
profiles-deleted-not-applied = Його не було застосовано, тож тека гри не змінилася.
profiles-deleted-applied =
    { $count ->
        [one] { $count } мод прибрано з теки гри. Він лишився у вашій бібліотеці.
        [few] { $count } моди прибрано з теки гри. Вони лишилися у вашій бібліотеці.
        [many] { $count } модів прибрано з теки гри. Вони лишилися у вашій бібліотеці.
       *[other] { $count } мода прибрано з теки гри. Вони лишилися у вашій бібліотеці.
    }
profiles-exported = Профіль «{ $name }» експортовано
profiles-imported = Профіль «{ $name }» імпортовано
profiles-imported-text = Його вибрано, але ще не застосовано.
profiles-imported-without =
    { $count ->
        [one] Профіль «{ $name }» імпортовано без { $count } мода
        [few] Профіль «{ $name }» імпортовано без { $count } модів
        [many] Профіль «{ $name }» імпортовано без { $count } модів
       *[other] Профіль «{ $name }» імпортовано без { $count } мода
    }
profiles-imported-without-text = Його вибрано, але ще не застосовано. Відсутні моди можна додати пізніше.
profiles-imported-downloading =
    { $count ->
        [one] Профіль «{ $name }» імпортовано. Завантажується { $count } мод
        [few] Профіль «{ $name }» імпортовано. Завантажуються { $count } моди
        [many] Профіль «{ $name }» імпортовано. Завантажуються { $count } модів
       *[other] Профіль «{ $name }» імпортовано. Завантажуються { $count } мода
    }
profiles-imported-downloading-text = Його вибрано, але ще не застосовано. Застосуйте його, коли завантаження завершаться.
profiles-open-downloads = Відкрити завантаження
profiles-undo = Скасувати
profiles-check-update = Перевірити оновлення deadloader
profiles-choose-another = Вибрати інший файл
profiles-switcher = Керувати профілями
profiles-saved-as = Збережено як
profiles-show-folder = Показати в теці
