# Activity (S7): what deadloader did — network requests, file operations and app events.
activity-title = Активность
activity-sub =
    { $days ->
        [one] Сетевые запросы, изменения файлов и события приложения deadloader. Журналы хранятся на вашем ПК { $days } день.
        [few] Сетевые запросы, изменения файлов и события приложения deadloader. Журналы хранятся на вашем ПК { $days } дня.
        [many] Сетевые запросы, изменения файлов и события приложения deadloader. Журналы хранятся на вашем ПК { $days } дней.
       *[other] Сетевые запросы, изменения файлов и события приложения deadloader. Журналы хранятся на вашем ПК { $days } дня.
    }
activity-open-logs = Открыть папку журналов
activity-logs-opened = Папка журналов открыта в Проводнике
activity-summary = Сегодня вкратце
activity-net-today = Сеть сегодня
activity-hosts-label = Хосты, к которым обращались сегодня. Выберите, чтобы отфильтровать
activity-hosts-contacted =
    { $count ->
        [one] { $count } хост
        [few] { $count } хоста
        [many] { $count } хостов
       *[other] { $count } хоста
    }
activity-host-title =
    { $count ->
        [one] { $count } запрос · { $source }. Выберите, чтобы отфильтровать
        [few] { $count } запроса · { $source }. Выберите, чтобы отфильтровать
        [many] { $count } запросов · { $source }. Выберите, чтобы отфильтровать
       *[other] { $count } запроса · { $source }. Выберите, чтобы отфильтровать
    }
activity-net-none-local = нет (локальный режим)
activity-net-none-yet = пока нет
activity-nothing-else = Больше ничего.
activity-blocked-lead =
    { $count ->
        [one] { $count } запрос к
        [few] { $count } запроса к
        [many] { $count } запросов к
       *[other] { $count } запроса к
    }
activity-blocked-tail =
    { $count ->
        [one] заблокирован до установки соединения.
        [few] заблокированы до установки соединения.
        [many] заблокированы до установки соединения.
       *[other] заблокированы до установки соединения.
    }
activity-blocked-short =
    { $count ->
        [one] { $count } запрос заблокирован, к хосту не обращались.
        [few] { $count } запроса заблокированы, к хостам не обращались.
        [many] { $count } запросов заблокированы, к хостам не обращались.
       *[other] { $count } запроса заблокированы, к хостам не обращались.
    }
activity-show-entry = Показать запись
activity-game-today = Папка игры сегодня
activity-show-in-files = Показать в «Файлах»
activity-game-none = без изменений
activity-no-game-changes = deadloader пока ничего не менял в папке игры.
activity-game-changes =
    { $count ->
        [one] { $count } изменение
        [few] { $count } изменения
        [many] { $count } изменений
       *[other] { $count } изменения
    }
activity-game-batches =
    { $count ->
        [one] за { $count } раз
        [few] за { $count } раза
        [many] за { $count } раз
       *[other] за { $count } раза
    }
activity-game-failed =
    { $count ->
        [one] { $count } с ошибкой
        [few] { $count } с ошибкой
        [many] { $count } с ошибкой
       *[other] { $count } с ошибкой
    }
activity-game-hardlink = связано: { $count }
activity-game-copy = скопировано: { $count }
activity-game-delete = удалено: { $count }
activity-game-rename = переименовано: { $count }
activity-game-write = записано: { $count }
activity-game-backup = сохранено в резервную копию: { $count }
activity-game-restore = восстановлено: { $count }
activity-game-gameinfo =
    { $count ->
        [one] gameinfo.gi обновлён { $count } раз
        [few] gameinfo.gi обновлён { $count } раза
        [many] gameinfo.gi обновлён { $count } раз
       *[other] gameinfo.gi обновлён { $count } раза
    }
activity-no-requests-today = Сегодня запросов не было.
activity-no-requests-yet = Запросов пока не было.
activity-local-short = Каталог выключен, и deadloader не выходит в сеть.
activity-never-contacted = С момента установки deadloader не обращался ни к одному хосту.
activity-tab-network = Сеть
activity-tab-files = Файлы
activity-tab-app = Приложение
activity-tab-off = выкл.
activity-tab-errors =
    { $count ->
        [one] · { $count } ошибка
        [few] · { $count } ошибки
        [many] · { $count } ошибок
       *[other] · { $count } ошибки
    }
activity-search = Поиск по журналу
activity-search-clear = Очистить поиск
activity-matches =
    { $count ->
        [one] { $count } совпадение
        [few] { $count } совпадения
        [many] { $count } совпадений
       *[other] { $count } совпадения
    }
activity-matches-more = совпадений: { $count }+
activity-f-time = Период
activity-f-purpose = Назначение
activity-f-host = Хост
activity-f-op = Операция
activity-f-level = Уровень
activity-f-result = Результат
activity-all = Все
activity-ok = OK
activity-errors = Ошибки
activity-range-hour = Последний час
activity-range-today = Сегодня
activity-range-7d = Последние 7 дней
activity-range-30d = Последние 30 дней
activity-clear-filters = Сбросить фильтры
activity-clear-all = Сбросить поиск и фильтры
activity-follow = Следить в реальном времени
activity-follow-tip = Показывать новые записи сверху сразу, как они появляются
activity-follow-on = Новые записи появляются сверху
activity-follow-paused = Приостановлено в { $time }
activity-show-new =
    { $count ->
        [one] Показать { $count } новую
        [few] Показать { $count } новые
        [many] Показать { $count } новых
       *[other] Показать { $count } новые
    }
activity-net-aria = Сетевые запросы, сначала новые
activity-files-aria = Файловые операции, сначала новые
activity-app-aria = События приложения, сначала новые
activity-c-redirects = Перенаправления
activity-c-time = Время
activity-c-purpose = Назначение
activity-c-request = Запрос
activity-c-status = Статус
activity-c-size = Размер
activity-c-duration = Длительность
activity-c-started-by = Инициатор
activity-c-source = Источник хоста
activity-c-op = Операция
activity-c-from-to = Откуда → куда
activity-c-result = Результат
activity-c-change = Часть изменения
activity-c-level = Уровень
activity-c-message = Сообщение
activity-to = в
activity-loading-more = Загрузка…
activity-p-catalog = Каталог
activity-p-thumbnail = Миниатюра
activity-p-description-image = Изображение в описании
activity-p-download = Загрузка
activity-p-update-check = Проверка обновлений
activity-src-builtin = Встроенный
activity-src-github = GitHub
activity-src-user = Добавлен вами
activity-src-user-image = Хост изображений
activity-src-blocked = Не разрешён
activity-src-long-builtin = Встроенный: GameBanana, часть deadloader
activity-src-long-github = GitHub: проверка обновлений deadloader, включена в настройках
activity-src-long-user = Добавлен пользователем: вы добавили его в разделе «Настройки → Дополнительно»
activity-src-long-user-image = Разрешённый хост изображений: вы разрешили его при загрузке изображения в описании
activity-src-long-blocked = Нет в списке разрешённых хостов
activity-by-auto = Авто
activity-by-user = Вы
activity-op-hardlink = Связь
activity-op-copy = Копирование
activity-op-rename = Переименование
activity-op-delete = Удаление
activity-op-write = Запись
activity-op-backup = Резервная копия
activity-op-restore = Восстановление
activity-lv-debug = Отладка
activity-lv-info = Инфо
activity-lv-warn = Предупреждение
activity-lv-error = Ошибка
activity-st-blocked = Заблокирован
activity-st-blocked-long = Заблокирован, к хосту не обращались
activity-st-failed = Сбой
activity-redirects =
    { $count ->
        [one] { $count } перенаправление
        [few] { $count } перенаправления
        [many] { $count } перенаправлений
       *[other] { $count } перенаправления
    }
activity-retries =
    { $count ->
        [one] { $count } повтор
        [few] { $count } повтора
        [many] { $count } повторов
       *[other] { $count } повтора
    }
activity-show-redirects = Показать перенаправления
activity-hide-redirects = Скрыть перенаправления
activity-hop-request = Шаг 1 · запрос
activity-hop-redirect = Шаг { $n } · перенаправление
activity-hop-retry = Шаг { $n } · попытка { $try }
activity-ms = { $ms } мс
activity-seconds = { $s } с
activity-no-match = Подходящих записей нет
activity-no-match-text = Выберите другой период или сбросьте фильтры и поиск.
activity-empty-title = Пока ничего
activity-empty-text = Здесь по мере появления показываются сетевые запросы, изменения в папке игры и события приложения.
activity-local-title = Локальный режим. Запросы не выполняются
activity-local-why = Каталог выключен, и deadloader не выходит в сеть. Изменения файлов и события приложения по-прежнему записываются на других вкладках.
activity-local-do = Включите каталог в настройках, чтобы просматривать GameBanana. Тогда каждый запрос будет появляться здесь.
activity-local-history = Запросы ниже были сделаны до включения локального режима.
activity-enable-catalog = Включить каталог
activity-details = Подробности записи журнала
activity-close-details = Закрыть подробности
activity-close-esc = Закрыть (Esc)
activity-why = Почему:
activity-todo = Что делать:
activity-open-advanced = Открыть «Настройки → Дополнительно»
activity-full-record = Полная запись
activity-hops-title = Перенаправления · { $count }
activity-user-hidden = Ваше имя пользователя Windows в журналах скрыто:
activity-settings-logs = Настройки → Журналы
activity-copy = Копировать запись
activity-copied = Скопировано
activity-kind-network = Сетевой запрос
activity-kind-files = Файловая операция
activity-kind-app = Событие приложения
activity-d-time = Время
activity-d-purpose = Назначение
activity-d-started-by = Инициатор
activity-d-request = Запрос
activity-d-source = Источник хоста
activity-d-status = Статус
activity-d-size = Размер
activity-d-duration = Длительность
activity-d-range = Диапазон
activity-d-error = Ошибка
activity-d-id = ID записи
activity-d-request-id = ID запроса
activity-d-operation = Операция
activity-d-from = Откуда
activity-d-to = Куда
activity-d-file = Файл
activity-d-result = Результат
activity-d-change = Часть изменения
activity-change-apply = Применён профиль «{ $profile }»
activity-change-rollback = Откат папки игры
activity-change-profile-removed = Удалён профиль «{ $profile }», его моды убраны из игры
activity-change-take-foreign = { $file } добавлен в библиотеку
activity-change-gameinfo-fixed = Строки deadloader добавлены в gameinfo.gi
activity-change-recovered = Прерванное изменение завершено при запуске
activity-d-sha256 = SHA-256
activity-d-level = Уровень
activity-d-message = Сообщение
activity-d-fields = Подробности
activity-status-after =
    { $count ->
        [one] { $status } после { $count } перенаправления
        [few] { $status } после { $count } перенаправлений
        [many] { $status } после { $count } перенаправлений
       *[other] { $status } после { $count } перенаправлений
    }
