# The Library (S4): header, states, list, mod details, overlaps (C1), deleting (D6).
library-title = Библиотека
library-total =
    { $count ->
        [one] { $count } мод
        [few] { $count } мода
        [many] { $count } модов
       *[other] { $count } мода
    }, { $size } на диске
library-loading = Читаем библиотеку…
library-filter-all = Все
library-filter-updates = С обновлением
library-filter-overlaps = Перекрываются
library-section-on = Включены в профиле { $name }
library-section-on-hint = Чем выше мод, тем он главнее
library-section-off = Выключены
library-section-off-hint = По имени
library-join = { $first }, { $next }
library-row-variant = вариант { $name }
library-covers = Перекрывает { $name }
library-covers-more = Перекрывает { $name } и ещё { $more }
library-covered = Перекрыт модом { $name }
library-covered-more = Перекрыт модом { $name } и ещё { $more }
library-note-damaged = Файлы повреждены
library-note-camera = В игре может сбиться камера
library-already-top = Он уже на самом верху
library-already-bottom = Он уже последний
library-profile-empty-title = В профиле { $name } пока нет модов
library-profile-empty-text = Включите что-нибудь из списка ниже или найдите новое в каталоге.
library-profile-empty-local = Включите что-нибудь из списка ниже.
library-not-checked = Обновления ещё не проверялись
library-checked-today = Обновления проверены сегодня в { $time }
library-checked-on = Обновления проверены { $date }
library-add-disk = Добавить с ПК
library-add-title = Добавить моды с ПК
library-add-filter = Файлы модов
library-added =
    { $count ->
        [one] В вашу библиотеку добавлен { $count } мод
        [few] В вашу библиотеку добавлено { $count } мода
        [many] В вашу библиотеку добавлено { $count } модов
       *[other] В вашу библиотеку добавлено { $count } мода
    }
library-check = Проверить обновления
library-checking = Проверка…
library-update-all = Обновить все
library-review = Посмотреть
library-undo = Отменить
library-cancel = Отмена
library-missing-what = Deadlock не найден
library-missing-why = Возможно, Steam или Deadlock не установлены или папка игры перемещена. Ваша библиотека по-прежнему работает. «Применить» и «Играть» снова заработают, когда папка игры найдётся.
library-choose-folder = Выбрать папку игры
library-search-again = Искать снова
library-gameinfo-reset-title = Deadlock обновился. Моды выключены
library-gameinfo-reset-text = Обновление убрало строки модов из gameinfo.gi. Deadlock запускается без модов, пока вы не нажмёте «Исправить».
library-gameinfo-fix-now = Исправить
library-pending = Ожидающие изменения
library-applying-what = Применяется профиль «{ $name }»…
library-applying-why = Можно продолжать работу. «Играть» снова станет доступна, когда это закончится.
library-applying-step = Шаг { $done } из { $total }
library-applying-linked = Связано файлов: { $count }
library-applying-copied = Скопировано файлов: { $count }
library-applying-both = Связано файлов: { $linked }, скопировано: { $copied }
library-applying-left-seconds = Осталось около { $seconds } с
library-applying-left-minutes = Осталось около { $minutes } мин { $seconds } с
library-show = Показать
library-search = Найти мод
library-search-clear = Очистить поиск
library-reorder-hint = Порядок: перетащите за маркер или наведите на него фокус и нажмите Пробел
library-toggle = { $name } включён
library-toggle-missing = Deadlock не найден. Выберите папку игры, чтобы применять изменения
library-grip = Переместить { $name }, позиция { $position } из { $total }
library-more = Другие действия для { $name }
library-live-picked = { $name } взят, позиция { $position } из { $total }. ↑ ↓ перемещают, Пробел кладёт, Esc отменяет.
library-live-moved = { $name }, позиция { $position } из { $total }.
library-live-moved-grabbed = { $name }, позиция { $position } из { $total }. Пробел кладёт, Esc отменяет.
library-live-dropped = { $name } положен на позицию { $position } из { $total }.
library-live-back = { $name } снова на позиции { $position } из { $total }.
library-live-drag = Отпустите, чтобы положить { $name } над { $above }, на позицию { $position } из { $total }.
library-unknown-author = Автор неизвестен
library-gamebanana = GameBanana
library-variants = Варианты
library-active = Активен
library-from = из { $archive }
library-toast-enabled = { $name } включён
library-toast-disabled = { $name } выключен
library-toast-variant = { $name }: вариант переключён на { $variant }
library-empty-title = Библиотека пуста
library-empty-text = Установите моды из каталога или добавьте файлы .vpk, .zip, .7z или .rar с вашего ПК. Файлы можно также перетащить в это окно.
library-empty-local-text = В локальном режиме каталог выключен. Добавьте файлы .vpk, .zip, .7z или .rar с вашего ПК или перетащите их в это окно.
library-browse = Открыть каталог
library-no-match-title = Ничего не нашлось
library-no-match-text = Попробуйте другое слово или другой фильтр.

## Mod details
library-open-mod-page = Страница мода
library-close-details = Закрыть сведения
library-is-on = Включён
library-place = , { $place }-й по порядку
library-is-off = Выключен
library-files-together = Они меняют разное, поэтому работают вместе.
library-delete-file = Удалить этот файл
library-up-to-date = { $version }, новее пока нет
library-others = Другие моды
library-no-overlaps = Ни с кем не пересекается
library-show-overlaps = Показать перекрытия
library-overlaps = Перекрытия
library-close-overlaps = Закрыть перекрытия
library-no-overlaps-title = Перекрытий нет
library-move-top = Поднять на самый верх
library-move-up = Выше
library-move-down = Ниже
library-version = Версия
library-no-version = Версия не указана
library-imported = Добавлен с вашего ПК
library-newer-in-library = В библиотеке есть более новая версия.
library-switch-to = Переключиться
library-delete-old = Удалить старые версии
library-older =
    { $count ->
        [one] Сохранена { $count } старая версия · { $size }
        [few] Сохранено { $count } старые версии · { $size }
        [many] Сохранено { $count } старых версий · { $size }
       *[other] Сохранено { $count } старой версии · { $size }
    }
library-files = Файлы мода
library-linked = Связан · без лишнего места на диске
library-copied = Скопирован · ещё { $size } на диске
library-not-in-game = Не в папке игры
library-local-mod = Локальный мод
library-name = Название в библиотеке
library-rename = Переименовать
library-link-label = Страница на GameBanana
library-link-hint = Вставьте адрес мода, чтобы проверять его обновления.
library-link = Связать
library-link-done = Связано: на странице найдено файлов — { $matched } из { $total }.
library-link-not-a-page = Это не страница мода на GameBanana. Вставьте адрес вида gamebanana.com/mods/123456.
library-link-removed = Этого мода больше нет на GameBanana.
library-link-failed = Не удалось прочитать страницу. Проверьте адрес и попробуйте ещё раз.
library-imported-from = Импортирован из
library-delete-mod = Удалить мод
library-open-folder = Открыть папку

## Overlaps (C1)
library-conflicts-sub = Два включённых мода меняют одни и те же файлы игры. Побеждает тот, что выше в списке.
library-wins = Побеждает
library-loses = Проигрывает
library-off = Выкл.
library-in-use = Используется
library-conflict-text = Оба меняют файлов: { $count }. Игра берёт эти файлы из { $winner }. Копии из { $loser } не используются.
library-conflict-off = Оба меняют файлов: { $count }. { $off } выключен, поэтому игра использует версии { $other }.
library-files-count =
    { $count ->
        [one] { $count } файл
        [few] { $count } файла
        [many] { $count } файлов
       *[other] { $count } файла
    }
library-show-more = Показать ещё { $count }
library-move-above = Поднять { $name } выше
library-disable = Выключить { $name }
library-pick-variant = Выбрать другой вариант
library-no-variants = Ни у одного мода нет вариантов
library-done-wins = Готово. Теперь побеждает { $name }
library-done-off = Готово. { $off } выключен, и используются файлы { $other }
library-identical = Одинаковые файлы (с той же контрольной суммой) не считаются конфликтами и не показываются.

## D6 Delete mod
library-d6-title = Удалить «{ $name }»?
library-d6-files-title = Удалить файлы «{ $name }»?
library-d6-what =
    { $count ->
        [one] { $count } файл · { $size }.
        [few] { $count } файла · { $size }.
        [many] { $count } файлов · { $size }.
       *[other] { $count } файла · { $size }.
    }
library-d6-profiles = Используется в профилях ({ $count }): { $names }. Мод будет убран из них и из папки игры.
library-d6-no-profiles = Ни один профиль его не использует.
library-d6-where = Удалить
library-d6-permanently = Навсегда
library-d6-recycle-bin = В корзину
library-d6-permanent-hint = Файлы будут удалены навсегда. Это нельзя отменить.
library-d6-bin-hint = Его можно будет восстановить из корзины Windows.
library-d6-confirm = Удалить мод
library-d6-confirm-files = Удалить файлы
library-deleted = { $name } удалён
library-deleted-files = Удалено файлов { $name }: { $count }

## A skin whose hero model was made before the game update of 16 October 2026 (the camera breaks with it)

library-camera = Камера
library-camera-old-title = Старая камера
library-camera-old-text = Этот скин сделан до обновления игры от 16 октября 2026 года. С ним камера оказывается внутри героя и перестаёт следовать за ним.
library-camera-old-hint = deadloader может сделать исправленную копию. Она займёт ещё { $size } на диске; исходный файл сохранится, к нему можно вернуться в любой момент.
library-camera-repair = Починить камеру
library-camera-repaired-title = Камера починена
library-camera-repaired-text = deadloader сделал исправленную копию этого скина и использует её. Исходный файл сохранён как предыдущая версия.
library-camera-use-original = Вернуть исходный файл
library-toast-camera-repaired = Камера у { $name } починена.
library-toast-camera-waits = Исправленный файл попадёт в игру, когда вы закроете Deadlock.
library-toast-camera-original = { $name } снова использует исходный файл.
