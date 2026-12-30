## Notifications

n1 = O Deadlock foi atualizado. Os mods estão de volta
    .why = A atualização removeu as linhas de mods do gameinfo.gi. O deadloader as adicionou de novo.
n2 = { $name } instalado e ativado
n3 =
    { $count ->
        [one] { $count } atualização de mod disponível
       *[other] { $count } atualizações de mods disponíveis
    }
n4 = O Deadlock está em execução
    .why = Suas alterações são aplicadas quando você fechar o jogo.
    .pending =
        { $count ->
            [one] { $count } alteração pendente
           *[other] { $count } alterações pendentes
        }
n5 =
    { $reason ->
        [completed] Uma alteração interrompida foi concluída
       *[undone] Uma alteração interrompida foi desfeita. Sua pasta do jogo está como estava
    }
n6 =
    { $count ->
        [one] { $count } arquivo na pasta de mods não foi adicionado pelo deadloader
       *[other] { $count } arquivos na pasta de mods não foram adicionados pelo deadloader
    }
n7 =
    { $when ->
        [today] Offline. Exibindo o catálogo salvo às { $saved }
       *[earlier] Offline. Exibindo o catálogo salvo em { $saved }
    }
    .why = Os downloads são retomados quando você voltar a ficar online.
n8 =
    { $count ->
        [one] Perfil “{ $name }” aplicado. { $count } mod ativado
       *[other] Perfil “{ $name }” aplicado. { $count } mods ativados
    }
n9 = O deadloader { $version } está disponível
n10 = O modo local está ligado
    .why = O catálogo está desligado e o deadloader não se conecta à internet.
n11 = O deadloader e o Deadlock estão em unidades diferentes, então os mods são copiados
    .why = Isso ocupa mais { $size } de espaço em disco.
n12 =
    { $count ->
        [one] O Deadlock foi fechado. { $count } alteração aplicada
       *[other] O Deadlock foi fechado. { $count } alterações aplicadas
    }

## Errors: what happened, why, what to do

e1 = O deadloader não consegue salvar seus dados.
    .why =
        { $reason ->
            [access_denied] O Windows não permite salvar arquivos na pasta do deadloader.exe, por exemplo dentro de Arquivos de Programas (Program Files).
            [in_use] Outro programa, geralmente um antivírus, está com um dos arquivos do deadloader aberto.
           *[other] O Windows não conseguiu salvar arquivos na pasta do deadloader.exe.
        }
    .todo =
        { $reason ->
            [in_use] Feche os outros programas e tente novamente.
           *[other] Mova a pasta do deadloader para um lugar onde você possa salvar arquivos, por exemplo D:\Games\deadloader.
        }
e2 =
    { $reason ->
        [steam] A Steam não abriu.
       *[other] O Deadlock não foi encontrado.
    }
    .why =
        { $reason ->
            [steam] A Steam não está instalada, ou o Windows não sabe abrir links da Steam.
           *[other] A Steam ou o Deadlock não está instalado, ou a pasta do jogo foi movida.
        }
    .todo =
        { $reason ->
            [steam] Abra a Steam você mesmo e continue por lá.
           *[other] Escolha a pasta do jogo você mesmo.
        }
e3 = Outro programa alterou o gameinfo.gi.
    .why = O arquivo não corresponde ao original. O Deadlock Mod Manager costuma fazer isso. O deadloader não sobrescreve alterações de outro programa.
    .todo = Verifique os arquivos do jogo na Steam. Depois, o deadloader adiciona as linhas dele.
e4 = O catálogo não está disponível.
    .why = O GameBanana mudou o funcionamento do catálogo, e esta versão do deadloader não consegue lê-lo. Sua biblioteca e seus perfis continuam funcionando.
    .todo = Verifique se há uma atualização do deadloader ou tente novamente mais tarde.
e5 = O GameBanana está sobrecarregado.
    .why =
        { $reason ->
            [rate_limited] Solicitações demais em pouco tempo.
            [server] O servidor do GameBanana informou um erro.
            [not_working] O GameBanana não está funcionando direito agora.
           *[other] Solicitações demais ou um erro no servidor.
        }
    .todo =
        { $wait ->
            [seconds]
                { $retry_in_s ->
                    [one] O deadloader tenta de novo em { $retry_in_s } segundo.
                   *[other] O deadloader tenta de novo em { $retry_in_s } segundos.
                }
           *[later] O deadloader tenta de novo em instantes.
        }
e6 =
    { $reason ->
        [gave_up] O mod não foi baixado.
       *[other] Falha no download.
    }
    .why =
        { $reason ->
            [local_mode] O modo local está ligado e o deadloader não se conecta à internet.
            [dns] O endereço do servidor de download não foi encontrado.
            [connect] O deadloader não conseguiu se conectar ao servidor de download.
            [tls] Não foi possível estabelecer uma conexão segura com o servidor de download.
            [timeout] O servidor demorou demais para responder.
            [connection_lost] A conexão foi perdida.
            [http_status] O servidor respondeu com um erro (HTTP { $status }).
            [gave_up] { "" }
           *[other] O download foi interrompido.
        }
    .todo =
        { $reason ->
            [local_mode] Ligue o catálogo em Configurações para baixar mods.
            [gave_up] Verifique sua conexão com a internet e tente novamente.
           *[other] Ele é retomado de onde parou.
        }
e7 = O arquivo baixado está corrompido.
    .why =
        { $reason ->
            [size] O tamanho dele não corresponde ao informado pelo GameBanana.
           *[checksum] A soma de verificação dele não corresponde à informada pelo GameBanana.
        }
    .todo = Baixe-o novamente.
e8 = Não é possível extrair o arquivo compactado.
    .why =
        { $reason ->
            [not_an_archive] O arquivo não é um arquivo ZIP, 7z ou RAR. Talvez o download esteja incompleto.
            [damaged] O arquivo compactado está corrompido.
            [encrypted] O arquivo compactado é protegido por senha.
            [unsupported] Ele usa um método de compactação que o deadloader não consegue ler.
            [not_a_vpk] { $entry } não é um arquivo .vpk válido.
           *[other] Ele está corrompido ou usa um formato não suportado.
        }
    .todo = Tente outro arquivo deste mod ou informe o problema ao autor.
e9 = O arquivo compactado é grande demais para ser extraído com segurança.
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] Extraído, ele ocuparia { $unpacked }. O limite é { $limit }.
                   *[no] Extraído, ele ultrapassa { $limit }.
                }
            [too_many_files]
                { $found ->
                    [one] Ele contém { $found } arquivo de mod. O limite é { $limit }.
                   *[other] Ele contém { $found } arquivos de mod. O limite é { $limit }.
                }
            [ratio] { $entry } está compactado mais de { $limit } vezes, o que é típico de um arquivo compactado malicioso.
            [memory] Para extraí-lo são necessários { $needed } de memória. O limite é { $limit }.
           *[other] Ele ultrapassa um dos limites de segurança para arquivos compactados.
        }
    .todo =
        { $reason ->
            [memory] Tente outro arquivo deste mod.
            [ratio] Instale-o só se você confiar na origem dele. Depois, aumente o limite em Configurações → Avançado.
           *[other] Se você confia nele, aumente o limite em Configurações → Downloads.
        }
e10 = Nenhum arquivo de mod neste arquivo compactado.
    .why =
        { $listing ->
            [files] Ele não contém arquivos .vpk, apenas { $contents }.
           *[empty] O arquivo compactado está vazio.
        }
    .todo = Tente outro arquivo deste mod. O deadloader instala só arquivos de mod .vpk.
e11 = Não é possível extrair arquivos RAR neste PC.
    .why = A ferramenta integrada do Windows não consegue ler este RAR, e nem o 7-Zip nem o WinRAR foram encontrados.
    .todo = Instale o 7-Zip (é gratuito) e tente novamente. O arquivo baixado foi mantido.
e12 = Espaço em disco insuficiente.
    .why =
        { $reason ->
            [space] São necessários { $needed } e só há { $available } livres.
           *[full] O disco está cheio.
        }
    .todo = Libere espaço ou exclua versões antigas de mods na Biblioteca e depois tente novamente.
e13 = Não é possível aplicar as alterações enquanto o Deadlock está em execução.
    .why = O Windows bloqueia os arquivos do jogo enquanto ele está em execução.
    .todo = Feche o Deadlock. O deadloader aplica as alterações logo em seguida.
e14 = Um arquivo de mod está ausente ou corrompido na biblioteca.
    .why = Ele foi alterado ou excluído fora do deadloader.
    .todo = Exclua o mod e instale-o de novo.
e15 = Não foi possível abrir o link.
    .why = Nenhum navegador padrão está definido no Windows.
    .todo = Copie o link e abra-o você mesmo.
e16 = Solicitação bloqueada.
    .why =
        { $reason ->
            [not_https] O servidor redirecionou para um endereço sem HTTPS. O deadloader não segue esses redirecionamentos.
            [bad_redirect] O servidor enviou um redirecionamento que o deadloader não consegue seguir.
            [too_many_redirects] O servidor redirecionou vezes demais.
           *[not_listed] { $host } não está na lista de hosts permitidos, então o deadloader não se conectou a ele.
        }
    .todo =
        { $reason ->
            [not_listed] Se você confia neste host, permita-o em Configurações → Avançado. Caso contrário, pode ignorar este aviso.
           *[not_https] Tente novamente mais tarde.
        }
e17 = Não foi possível importar o perfil.
    .why =
        { $reason ->
            [newer] Ele foi criado por uma versão mais recente do deadloader.
            [unreadable] Não é possível ler o arquivo. Ele pode ter sido movido, excluído ou aberto por outro programa.
           *[not_a_profile] O arquivo não é um perfil do deadloader.
        }
    .todo =
        { $reason ->
            [newer] Atualize o deadloader e importe o perfil novamente.
            [unreadable] Verifique se o arquivo ainda existe e se nenhum outro programa está com ele aberto, depois tente novamente.
           *[not_a_profile] Verifique se você escolheu o arquivo certo.
        }
e18 = Não foi possível alterar os arquivos na pasta do jogo.
    .why =
        { $reason ->
            [access_denied] O Windows negou o acesso à pasta do jogo.
            [in_use] Um arquivo está em uso por outro programa, como um antivírus ou outro gerenciador de mods.
           *[other] O Windows não conseguiu alterar os arquivos.
        }
    .todo = Feche os outros programas e tente novamente.
e19 = Não foi possível carregar a imagem.
    .why =
        { $reason ->
            [no_response] O host não respondeu.
            [not_an_image] O arquivo não é uma imagem.
            [too_large] A imagem é grande demais.
           *[other] O host não enviou uma imagem utilizável.
        }
    .todo = O espaço reservado continua. Você pode tentar novamente.
e20 = Há mods demais ativados.
    .why =
        { $free ->
            [one] O jogo pode carregar mais { $free } arquivo de mod. Este perfil precisa de { $wanted }.
           *[other] O jogo pode carregar mais { $free } arquivos de mod. Este perfil precisa de { $wanted }.
        }
    .todo = Desative alguns mods ou escolha menos complementos.
e21 = Já existe um perfil chamado “{ $name }”.
    .why = Maiúsculas e minúsculas não contam, então “Main” e “main” são o mesmo nome.
    .todo = Escolha outro nome.
e22 = “{ $name }” não pode ser usado como nome de perfil.
    .why = O Windows não aceita esse nome de arquivo. Exemplos: CON, um ponto no final ou qualquer um dos caracteres \ / : * ? " < > |.
    .todo = Escolha outro nome.
e23 = O deadloader não consegue ler seu arquivo { $file }.
    .why =
        { $reason ->
            [damaged_at] O arquivo está corrompido (linha { $line }, coluna { $column }).
            [damaged] O arquivo está corrompido.
            [newer] Ele foi criado por uma versão mais recente do deadloader.
           *[invalid] O conteúdo dele não é o que o deadloader espera.
        }
    .todo =
        { $kind ->
            [settings] Por enquanto, as configurações padrão são usadas. O arquivo fica como está.
            [manifest] Restaure o manifest.json.bak ou atualize o deadloader.
           *[other] Restaure o arquivo de um backup ou atualize o deadloader.
        }
e24 = O arquivo não está mais no GameBanana.
    .why = O autor o removeu ou substituiu.
    .todo = Abra a página do mod para escolher outro arquivo ou verifique se há atualizações do mod.
e25 = O GameBanana recusou a solicitação.
    .why = O servidor respondeu com o código { $status }. Normalmente isso é temporário.
    .todo = Tente novamente mais tarde. Se continuar acontecendo, informe na página do deadloader no GitHub.
e26 = Não foi possível reparar a câmera desta skin.
    .why =
        { $reason ->
            [unsupported] O modelo de herói dela está gravado de um jeito que o deadloader não sabe reescrever; nada foi alterado.
            [nothing] O deadloader não encontrou no arquivo nenhum modelo de herói com a câmera antiga.
            [unreadable] Não foi possível ler o arquivo da biblioteca.
           *[not_repaired] A cópia corrigida ainda tinha a câmera antiga, então o deadloader a descartou.
        }
    .todo = Atualize o mod se o autor tiver uma versão mais recente, ou deixe-o desativado. O arquivo original não foi alterado.
e27 = O mod não foi baixado.
    .why = Este arquivo não está disponível no GameBanana no momento.
    .todo = Tente novamente mais tarde ou escolha outro arquivo na página do mod.
internal = Algo deu errado dentro do deadloader.
    .why = É um bug do deadloader. Você não fez nada de errado.
    .todo = Tente novamente. Se continuar acontecendo, relate o problema e inclua a entrada do log que está em Detalhes.

## Buttons named in the texts above

action-retry = Tentar novamente
action-open-release-page = Abrir página da versão

## Shared pieces

log-entry = Entrada do log { $id }
list-more = mais { $count }

## Sizes, labelled like Windows Explorer labels them

size-bytes =
    { $count ->
        [one] { $count } byte
       *[other] { $count } bytes
    }
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
