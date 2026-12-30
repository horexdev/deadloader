# Several files of one mod that change the same things: the choice after an install, the mod's details and what the
# Library says about them.
versions-title-one = Какой вариант включить?
versions-lead-one =
    { $count ->
        [one] В архиве { $count } вариант { $name }. Они меняют одно и то же, поэтому в игре виден только один.
        [few] В архиве { $count } варианта { $name }. Они меняют одно и то же, поэтому в игре виден только один.
        [many] В архиве { $count } вариантов { $name }. Они меняют одно и то же, поэтому в игре виден только один.
       *[other] В архиве { $count } варианта { $name }. Они меняют одно и то же, поэтому в игре виден только один.
    }
versions-title-several = Что включить?
versions-lead-several = Файлы { $name } меняют одно и то же. Где они пересекаются, виден тот, что выше.
versions-note = Где они пересекаются, виден тот, что выше.
versions-several = Включить несколько сразу
versions-one = Оставить один вариант
versions-turn-on = Включить
versions-turn-on-files =
    { $count ->
        [one] Включить { $count } файл
        [few] Включить { $count } файла
        [many] Включить { $count } файлов
       *[other] Включить { $count } файла
    }
versions-row =
    { $count ->
        [one] { $count } вариант сразу
        [few] { $count } варианта сразу
        [many] { $count } вариантов сразу
       *[other] { $count } варианта сразу
    }
versions-change-order = Новый порядок сверху вниз: { $files }
versions-applied-order = { $name }: изменён порядок вариантов
