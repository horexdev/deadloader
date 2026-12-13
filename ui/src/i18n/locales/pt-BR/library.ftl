# The Library (S4): header, states, list, mod details, conflicts (C1), deleting (D6).
library-title = Biblioteca
library-profile = Perfil
library-enabled-count = { $enabled } de { $total } ativados
library-disk = { $size } no disco
library-not-checked = Atualizações ainda não verificadas
library-checked-today = Atualizações verificadas hoje às { $time }
library-checked-on = Atualizações verificadas em { $date }
library-game-not-found = Jogo não encontrado
library-add-disk = Adicionar do seu PC
library-add-title = Adicionar mods do seu PC
library-add-filter = Arquivos de mod
library-added =
    { $count ->
        [one] { $count } mod adicionado à sua biblioteca
       *[other] { $count } mods adicionados à sua biblioteca
    }
library-check = Procurar atualizações
library-checking = Procurando…
library-update-all = Atualizar tudo
library-review = Ver
library-undo = Desfazer
library-cancel = Cancelar
library-missing-what = O Deadlock não foi encontrado
library-missing-why = Talvez a Steam ou o Deadlock não esteja instalado, ou a pasta do jogo mudou de lugar. Sua biblioteca continua funcionando. Aplicar e Jogar voltam quando a pasta do jogo for encontrada.
library-choose-folder = Escolher a pasta do jogo
library-search-again = Procurar de novo
library-gameinfo-reset-title = O Deadlock foi atualizado. Os mods estão desativados
library-gameinfo-reset-text = A atualização removeu as linhas de mods do gameinfo.gi. O Deadlock inicia sem mods até você apertar Corrigir agora.
library-gameinfo-fix-now = Corrigir agora
library-running-what = O Deadlock está em execução
library-running-why = Suas alterações são aplicadas quando você fechar o jogo.
library-pending = Alterações pendentes
library-switch-what = O perfil { $name } ainda não está no jogo
library-switch-why = O jogo ainda tem { $applied }. Aplique { $name } agora ou aperte Jogar para aplicá-lo e iniciar o jogo.
library-switch-why-first = Aplique { $name } agora ou aperte Jogar para aplicá-lo e iniciar o jogo.
library-review-switch = Ver a troca
library-applying-what = Aplicando o perfil { $name }…
library-applying-why = Você pode continuar navegando. Jogar volta quando isto terminar.
library-applying-step = Etapa { $done } de { $total }
library-applying-linked =
    { $count ->
        [one] { $count } arquivo vinculado
       *[other] { $count } arquivos vinculados
    }
library-applying-copied =
    { $count ->
        [one] { $count } arquivo copiado
       *[other] { $count } arquivos copiados
    }
library-applying-both =
    { $linked ->
        [one] { $linked } arquivo vinculado
       *[other] { $linked } arquivos vinculados
    }, { $copied ->
        [one] { $copied } copiado
       *[other] { $copied } copiados
    }
library-applying-left-seconds = Faltam cerca de { $seconds } s
library-applying-left-minutes = Faltam cerca de { $minutes } min { $seconds } s
library-show = Mostrar
library-tab-all = Todos
library-tab-enabled = Ativados
library-tab-disabled = Desativados
library-tab-updates = Atualizações
library-tab-conflicts = Conflitos
library-tab-local = Locais
library-search = Pesquisar na biblioteca
library-search-clear = Limpar pesquisa
library-higher-wins = Quando dois mods alteram o mesmo arquivo, vence o que está mais acima na lista.
library-reorder-hint = Reordenar: arraste a alça, ou foque nela e aperte Espaço
library-list-label = Mods do perfil { $name }, por prioridade
library-toggle = { $name } ativado
library-toggle-missing = O Deadlock não foi encontrado. Escolha a pasta do jogo para aplicar alterações
library-grip = Mover { $name }, posição { $position } de { $total }
library-more = Mais ações para { $name }
library-show-variants = Mostrar variantes
library-hide-variants = Ocultar variantes
library-show-addons = Mostrar complementos
library-hide-addons = Ocultar complementos
library-live-picked = { $name } pego, posição { $position } de { $total }. ↑ ↓ move, Espaço solta, Esc cancela.
library-live-moved = { $name }, posição { $position } de { $total }.
library-live-moved-grabbed = { $name }, posição { $position } de { $total }. Espaço solta, Esc cancela.
library-live-dropped = { $name } solto na posição { $position } de { $total }.
library-live-back = { $name } está de volta à posição { $position } de { $total }.
library-live-drag = Solte para colocar { $name } acima de { $above }, na posição { $position } de { $total }.
library-badge-pending = Pendente
library-badge-damaged = Arquivos danificados
library-badge-update = Atualização disponível
library-badge-wins = Conflito · vence
library-badge-loses = Conflito · perde
library-badge-variants =
    { $count ->
        [one] { $count } variante
       *[other] { $count } variantes
    }
library-badge-local = Local
library-badge-copied = Copiado · +{ $size }
library-local = Local
library-unknown-author = Autor desconhecido
library-gamebanana = GameBanana
library-from-disk = do seu PC
library-addons-sub =
    { $count ->
        [one] + { $count } complemento
       *[other] + { $count } complementos
    }
library-variants = Variantes
library-variants-downloaded = { $count } baixadas
library-active = Ativa
library-select-to-switch = Selecione para trocar
library-parts = Arquivos deste mod
library-main-files = Arquivos principais
library-from = de { $archive }
library-on-with-mod = Ativado junto com o mod · { $size }
library-remove-addon = Remover complemento
library-toast-enabled = { $name } ativado
library-toast-disabled = { $name } desativado
library-toast-variant = { $name } trocado para { $variant }
library-empty-title = Sua biblioteca está vazia
library-empty-text = Instale mods do catálogo ou adicione arquivos .vpk, .zip, .7z ou .rar do seu PC. Você também pode soltar arquivos nesta janela.
library-empty-local-text = No modo local, o catálogo fica desligado. Adicione arquivos .vpk, .zip, .7z ou .rar do seu PC ou solte-os nesta janela.
library-browse = Explorar o catálogo
library-no-match-title = Nenhum mod aqui
library-no-match-text = Nenhum mod corresponde a esta aba e a esta pesquisa. Tente outra aba ou limpe a pesquisa.

## Mod details
library-details = Detalhes do mod
library-open-mod-page = Abrir a página do mod
library-close-details = Fechar detalhes
library-enabled-in = Ativado em { $profile }
library-position = Posição { $position } de { $total }
library-move-top = Mover para o topo
library-move-up = Mover para cima
library-move-down = Mover para baixo
library-version = Versão
library-no-version = Nenhuma versão informada
library-from-gamebanana = Do GameBanana
library-imported = Adicionado do seu PC
library-newer-in-library = Há uma versão mais nova na biblioteca.
library-switch-to = Trocar para
library-delete-old = Excluir versões antigas
library-no-older = Nenhuma versão antiga guardada
library-older =
    { $count ->
        [one] { $count } versão antiga guardada · { $size }
       *[other] { $count } versões antigas guardadas · { $size }
    }
library-files = Arquivos
library-on-disk = { $size } no disco
library-linked = Vinculado · sem espaço extra em disco
library-copied = Copiado · mais { $size } de espaço em disco
library-not-in-game = Fora da pasta do jogo
library-local-mod = Mod local
library-name = Nome na sua biblioteca
library-rename = Renomear
library-link-label = Página no GameBanana
library-link-hint = Cole o endereço do mod para verificar as atualizações dele.
library-link = Vincular
library-link-done = Vinculado: { $matched } de { $total } arquivos encontrados na página.
library-link-not-a-page = Isto não é uma página de mod do GameBanana. Cole um endereço como gamebanana.com/mods/123456.
library-link-removed = Este mod não está mais no GameBanana.
library-link-failed = Não foi possível ler a página. Confira o endereço e tente de novo.
library-imported-from = Importado de
library-no-conflicts = Sem conflitos com outros mods ativados
library-conflict-wins =
    { $count ->
        [one] Vence { $name } · { $count } arquivo
       *[other] Vence { $name } · { $count } arquivos
    }
library-conflict-loses =
    { $count ->
        [one] Perde para { $name } · { $count } arquivo
       *[other] Perde para { $name } · { $count } arquivos
    }
library-show-conflicts = Mostrar conflitos
library-delete-mod = Excluir mod…
library-open-folder = Abrir pasta

## Conflicts (C1)
library-conflicts-sub = Dois mods ativados alteram os mesmos arquivos do jogo. Vence o que está mais acima na lista.
library-close-conflicts = Fechar conflitos
library-no-conflicts-title = Sem conflitos
library-wins = Vence
library-loses = Perde
library-off = Desativado
library-in-use = Em uso
library-conflict-text =
    { $count ->
        [one] Os dois alteram { $count } arquivo. O jogo usa a versão de { $winner }. A cópia de { $loser } não é usada.
       *[other] Os dois alteram { $count } arquivos. O jogo usa as versões de { $winner }. As cópias desses arquivos de { $loser } não são usadas.
    }
library-conflict-off =
    { $count ->
        [one] Os dois alteram { $count } arquivo. { $off } está desativado, então o jogo usa a versão de { $other }.
       *[other] Os dois alteram { $count } arquivos. { $off } está desativado, então o jogo usa as versões de { $other }.
    }
library-files-count =
    { $count ->
        [one] { $count } arquivo
       *[other] { $count } arquivos
    }
library-show-more = Mostrar mais { $count }
library-move-above = Colocar { $name } acima
library-disable = Desativar { $name }
library-pick-variant = Escolher outra variante
library-no-variants = Nenhum dos dois mods tem variantes
library-done-wins = Pronto. Agora { $name } vence
library-done-off = Pronto. { $off } está desativado e os arquivos de { $other } são usados
library-identical = Arquivos idênticos (mesma soma de verificação) não são conflitos e não aparecem aqui.

## D6 Delete mod
library-d6-title = Excluir “{ $name }”?
library-d6-files-title = Excluir as versões antigas de “{ $name }”?
library-d6-what =
    { $count ->
        [one] { $count } arquivo · { $size }.
       *[other] { $count } arquivos · { $size }.
    }
library-d6-profiles =
    { $count ->
        [one] Usado em { $count } perfil: { $names }. Ele será removido desse perfil e da pasta do jogo.
       *[other] Usado em { $count } perfis: { $names }. Ele será removido deles e da pasta do jogo.
    }
library-d6-no-profiles = Nenhum perfil o usa.
library-d6-where = Excluir
library-d6-permanently = Permanentemente
library-d6-recycle-bin = Para a Lixeira
library-d6-permanent-hint = Os arquivos são excluídos para sempre. Não dá para desfazer.
library-d6-bin-hint = Você pode restaurá-lo pela Lixeira do Windows.
library-d6-confirm = Excluir mod
library-d6-confirm-files = Excluir arquivos
library-deleted = { $name } excluído
library-deleted-files =
    { $count ->
        [one] { $count } arquivo de { $name } excluído
       *[other] { $count } arquivos de { $name } excluídos
    }

## A skin whose hero model was made before the game update of 16 October 2026 (the camera breaks with it)

library-badge-camera = Câmera antiga
library-camera = Câmera
library-camera-old-title = Câmera antiga
library-camera-old-text = Esta skin foi feita antes da atualização do jogo de 16 de outubro de 2026. Com ela, a câmera fica dentro do herói e para de segui-lo.
library-camera-old-hint = O deadloader pode criar uma cópia corrigida. Ela ocupa mais { $size } no disco; o arquivo original é mantido e você pode voltar a ele quando quiser.
library-camera-repair = Reparar câmera
library-camera-repaired-title = Câmera reparada
library-camera-repaired-text = O deadloader criou uma cópia corrigida desta skin e a está usando. O arquivo original é mantido como versão anterior.
library-camera-use-original = Usar o original
library-toast-camera-repaired = Câmera de { $name } reparada.
library-toast-camera-waits = O arquivo reparado vai para o jogo quando você fechar o Deadlock.
library-toast-camera-original = { $name } voltou a usar o arquivo original.
