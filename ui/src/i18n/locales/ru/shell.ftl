# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Основная навигация
nav-catalog = Каталог
nav-library = Библиотека
nav-profiles = Профили
nav-downloads = Загрузки
nav-activity = Активность
nav-settings = Настройки
nav-downloads-count = Загрузки · { $count }
sidebar-collapse = Свернуть боковую панель
sidebar-collapse-hint = Свернуть боковую панель. F6 переключает между панелью и страницей
sidebar-expand = Развернуть боковую панель
sidebar-close = Закрыть боковую панель
profile-applied = В игре
profile-not-applied = Ещё не в игре
profile-button = Профиль { $name } · { $state }
# Another profile is in the game: all the mods change, so no number.
profile-see-switch = Посмотреть изменения
profile-see-changes =
    { $count ->
        [one] Посмотреть { $count } изменение
        [few] Посмотреть { $count } изменения
        [many] Посмотреть { $count } изменений
       *[other] Посмотреть { $count } изменения
    }
game-found = Deadlock найден
game-running = Deadlock запущен
game-missing = Deadlock не найден
game-on-drive = Deadlock на { $drive }
game-at-path = { $status } · { $path }
game-title = { $what }. Нажмите, чтобы открыть «Настройки → Игра»
# The line "Deadlock on D:, online": the game, the separator, the network.
status-separator = {", "}
status-online = в сети
status-offline = нет сети
status-local = локальный режим
network-offline = Нет сети
network-title-online = В сети. Нажмите, чтобы открыть «Активность»
network-title-running =
    В сети. { $count ->
        [one] Выполняется { $count } запрос
        [few] Выполняются { $count } запроса
        [many] Выполняется { $count } запросов
       *[other] Выполняется { $count } запроса
    }. Нажмите, чтобы открыть «Активность»
network-title-offline = Нет сети. Показан каталог, сохранённый в { $time }. Нажмите, чтобы открыть «Активность»
network-title-local = Локальный режим. Сетевых запросов нет. Нажмите, чтобы открыть «Активность»
play = Играть
play-applying = Применение…
play-running = Deadlock уже запущен
play-missing = Deadlock не найден. Сначала выберите папку игры
window-minimize = Свернуть
window-maximize = Развернуть
window-close = Закрыть
play-confirm-title = Применить «{ $profile }» и запустить Deadlock?
play-confirm-off =
    { $count ->
        [one] { $count } мод будет выключен:
        [few] { $count } мода будут выключены:
        [many] { $count } модов будут выключены:
       *[other] { $count } мода будут выключены:
    }
play-confirm-on =
    { $count ->
        [one] { $count } мод будет включён: { $mods }.
        [few] { $count } мода будут включены: { $mods }.
        [many] { $count } модов будут включены: { $mods }.
       *[other] { $count } мода будут включены: { $mods }.
    }
play-confirm-keep = «{ $applied }» останется в ваших профилях. К нему можно вернуться в любой момент.
play-confirm-cancel = Отмена
play-confirm-play = Применить и играть
toast-dismiss = Скрыть

# What the start found (toasts).
notice-swept = Удалены лишние файлы библиотеки, которые не использовал ни один мод: { $count }
notice-broken-profiles = Профили, которые не удалось прочитать: { $names }
notice-broken-profiles-text = Их файлы оставлены как есть.
notice-settings-corrected = Некоторые настройки возвращены к значениям по умолчанию
notice-settings-corrected-text = В записанном виде их нельзя было использовать: { $fields }.
notice-open-profiles = Открыть профили
notice-open-settings = Открыть настройки
