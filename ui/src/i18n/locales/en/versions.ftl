# Several files of one mod that change the same things: the choice after an install, the mod's details and what the
# Library says about them.
versions-title-one = Which variant to turn on?
versions-lead-one =
    { $count ->
        [one] The archive has { $count } variant of { $name }. They change the same things, so the game shows only one.
       *[other] The archive has { $count } variants of { $name }. They change the same things, so the game shows only one.
    }
versions-title-several = What to turn on?
versions-lead-several = The files of { $name } change the same things. Where they overlap, the higher one shows.
versions-note = Where they overlap, the higher one shows.
versions-several = Turn on several at once
versions-one = Keep one variant
versions-turn-on = Turn on
versions-turn-on-files =
    { $count ->
        [one] Turn on { $count } file
       *[other] Turn on { $count } files
    }
versions-row =
    { $count ->
        [one] { $count } variant at once
       *[other] { $count } variants at once
    }
versions-change-order = New order, top first: { $files }
versions-applied-order = { $name }: order of the variants changed
