# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Основна навігація
nav-catalog = Каталог
nav-library = Бібліотека
nav-profiles = Профілі
nav-downloads = Завантаження
nav-activity = Активність
nav-settings = Налаштування
nav-downloads-count = Завантаження · { $count }
sidebar-collapse = Згорнути бічну панель
sidebar-collapse-hint = Згорнути бічну панель. F6 перемикає між панеллю і сторінкою
sidebar-expand = Розгорнути бічну панель
sidebar-close = Закрити бічну панель
profile-applied = У грі
profile-not-applied = Ще не в грі
profile-button = Профіль { $name } · { $state }
# Another profile is in the game: all the mods change, so no number.
profile-see-switch = Переглянути зміни
profile-see-changes =
    { $count ->
        [one] Переглянути { $count } зміну
        [few] Переглянути { $count } зміни
        [many] Переглянути { $count } змін
       *[other] Переглянути { $count } зміни
    }
game-found = Deadlock знайдено
game-running = Deadlock запущено
game-missing = Deadlock не знайдено
game-on-drive = Deadlock на { $drive }
game-at-path = { $status } · { $path }
game-title = { $what }. Натисніть, щоб відкрити «Налаштування → Гра»
# The line "Deadlock on D:, online": the game, the separator, the network.
status-separator = {", "}
status-online = у мережі
status-offline = немає мережі
status-local = локальний режим
network-offline = Немає мережі
network-title-online = У мережі. Натисніть, щоб відкрити «Активність»
network-title-running =
    У мережі. { $count ->
        [one] Виконується { $count } запит
        [few] Виконуються { $count } запити
        [many] Виконується { $count } запитів
       *[other] Виконується { $count } запиту
    }. Натисніть, щоб відкрити «Активність»
network-title-offline = Немає мережі. Показано каталог, збережений о { $time }. Натисніть, щоб відкрити «Активність»
network-title-local = Локальний режим. Мережевих запитів немає. Натисніть, щоб відкрити «Активність»
play = Грати
play-applying = Застосування…
play-running = Deadlock уже запущено
play-missing = Deadlock не знайдено. Спочатку виберіть теку гри
window-minimize = Згорнути
window-maximize = Розгорнути
window-close = Закрити
play-confirm-title = Застосувати «{ $profile }» і запустити Deadlock?
play-confirm-off =
    { $count ->
        [one] { $count } мод буде вимкнено:
        [few] { $count } моди буде вимкнено:
        [many] { $count } модів буде вимкнено:
       *[other] { $count } мода буде вимкнено:
    }
play-confirm-on =
    { $count ->
        [one] { $count } мод буде увімкнено: { $mods }.
        [few] { $count } моди буде увімкнено: { $mods }.
        [many] { $count } модів буде увімкнено: { $mods }.
       *[other] { $count } мода буде увімкнено: { $mods }.
    }
play-confirm-keep = «{ $applied }» залишиться у ваших профілях. До нього можна повернутися будь-коли.
play-confirm-cancel = Скасувати
play-confirm-play = Застосувати й грати
toast-dismiss = Сховати

# What the start found (toasts).
notice-swept = Видалено зайві файли бібліотеки, які не використовував жоден мод: { $count }
notice-broken-profiles = Профілі, які не вдалося прочитати: { $names }
notice-broken-profiles-text = Їхні файли залишено як є.
notice-settings-corrected = Деякі налаштування повернуто до типових значень
notice-settings-corrected-text = У записаному вигляді їх не можна було використати: { $fields }.
notice-open-profiles = Відкрити профілі
notice-open-settings = Відкрити налаштування
