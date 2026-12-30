# Several files of one mod that change the same things: the choice after an install, the mod's details and what the
# Library says about them.
versions-title-one = Qual variante ativar?
versions-lead-one =
    { $count ->
        [one] O arquivo compactado tem { $count } variante de { $name }. Elas mudam as mesmas coisas, então só uma aparece no jogo.
       *[other] O arquivo compactado tem { $count } variantes de { $name }. Elas mudam as mesmas coisas, então só uma aparece no jogo.
    }
versions-title-several = O que ativar?
versions-lead-several = Os arquivos de { $name } mudam as mesmas coisas. Onde eles se sobrepõem, aparece o que está mais acima.
versions-note = Onde eles se sobrepõem, aparece o que está mais acima.
versions-several = Ativar várias ao mesmo tempo
versions-one = Manter só uma variante
versions-turn-on = Ativar
versions-turn-on-files =
    { $count ->
        [one] Ativar { $count } arquivo
       *[other] Ativar { $count } arquivos
    }
versions-row =
    { $count ->
        [one] { $count } variante ao mesmo tempo
       *[other] { $count } variantes ao mesmo tempo
    }
versions-change-order = Nova ordem, de cima para baixo: { $files }
versions-applied-order = { $name }: ordem das variantes alterada
