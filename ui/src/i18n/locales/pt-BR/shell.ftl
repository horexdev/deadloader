# The window frame and the sidebar: title bar, navigation, profile, game and network status, Play, D13.
nav-main = Navegação principal
nav-catalog = Catálogo
nav-library = Biblioteca
nav-profiles = Perfis
nav-downloads = Downloads
nav-activity = Atividade
nav-settings = Configurações
nav-downloads-count = Downloads · { $count }
sidebar-collapse = Recolher a barra lateral
sidebar-collapse-hint = Recolher a barra lateral. F6 alterna entre a barra lateral e a página
sidebar-expand = Expandir a barra lateral
sidebar-close = Fechar a barra lateral
profile-applied = No jogo
profile-not-applied = Ainda não está no jogo
profile-button = Perfil { $name } · { $state }
# Another profile is in the game: all the mods change, so no number.
profile-see-switch = Ver alterações
profile-see-changes =
    { $count ->
        [one] Ver { $count } alteração
       *[other] Ver { $count } alterações
    }
game-found = Deadlock encontrado
game-running = O Deadlock está aberto
game-missing = Deadlock não encontrado
game-on-drive = Deadlock em { $drive }
game-at-path = { $status } · { $path }
game-title = { $what }. Clique para abrir Configurações → Jogo
# The line "Deadlock on D:, online": the game, the separator, the network.
status-separator = {", "}
status-online = online
status-offline = offline
status-local = modo local
network-offline = Offline
network-title-online = Online. Clique para abrir a Atividade
network-title-running =
    Online. { $count ->
        [one] { $count } solicitação em andamento
       *[other] { $count } solicitações em andamento
    }. Clique para abrir a Atividade
network-title-offline = Offline. Exibindo o catálogo salvo às { $time }. Clique para abrir a Atividade
network-title-local = Modo local. Nenhuma solicitação de rede. Clique para abrir a Atividade
play = Jogar
play-applying = Aplicando…
play-running = O Deadlock já está em execução
play-missing = O Deadlock não foi encontrado. Escolha primeiro a pasta do jogo
window-minimize = Minimizar
window-maximize = Maximizar
window-close = Fechar
play-confirm-title = Aplicar { $profile } e iniciar o Deadlock?
play-confirm-off =
    { $count ->
        [one] 1 mod será desativado:
       *[other] { $count } mods serão desativados:
    }
play-confirm-on =
    { $count ->
        [one] 1 mod será ativado: { $mods }.
       *[other] { $count } mods serão ativados: { $mods }.
    }
play-confirm-keep = { $applied } continua nos seus perfis. Você pode voltar a qualquer momento.
play-confirm-cancel = Cancelar
play-confirm-play = Aplicar e jogar
toast-dismiss = Dispensar

# What the start found (toasts).
notice-swept = Arquivos que sobraram na biblioteca e que nenhum mod usava foram excluídos: { $count }
notice-broken-profiles = Perfis que não puderam ser lidos: { $names }
notice-broken-profiles-text = Os arquivos deles ficam como estão.
notice-settings-corrected = Algumas configurações voltaram aos valores padrão
notice-settings-corrected-text = Não dava para usá-las como estavam escritas: { $fields }.
notice-open-profiles = Abrir Perfis
notice-open-settings = Abrir Configurações
