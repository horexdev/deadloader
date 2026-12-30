# Several files of one mod that change the same things: the choice after an install, the mod's details and what the
# Library says about them.
versions-title-one = Який варіант увімкнути?
versions-lead-one =
    { $count ->
        [one] В архіві { $count } варіант { $name }. Вони змінюють те саме, тому в грі видно лише один.
        [few] В архіві { $count } варіанти { $name }. Вони змінюють те саме, тому в грі видно лише один.
        [many] В архіві { $count } варіантів { $name }. Вони змінюють те саме, тому в грі видно лише один.
       *[other] В архіві { $count } варіанта { $name }. Вони змінюють те саме, тому в грі видно лише один.
    }
versions-title-several = Що ввімкнути?
versions-lead-several = Файли { $name } змінюють те саме. Де вони перетинаються, видно той, що вище.
versions-note = Де вони перетинаються, видно той, що вище.
versions-several = Увімкнути кілька одразу
versions-one = Залишити один варіант
versions-turn-on = Увімкнути
versions-turn-on-files =
    { $count ->
        [one] Увімкнути { $count } файл
        [few] Увімкнути { $count } файли
        [many] Увімкнути { $count } файлів
       *[other] Увімкнути { $count } файла
    }
versions-row =
    { $count ->
        [one] { $count } варіант одразу
        [few] { $count } варіанти одразу
        [many] { $count } варіантів одразу
       *[other] { $count } варіанта одразу
    }
versions-change-order = Новий порядок згори вниз: { $files }
versions-applied-order = { $name }: змінено порядок варіантів
