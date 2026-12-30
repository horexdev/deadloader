## Notifications

n1 = O Deadlock foi atualizado. Os mods estão de volta
    .why = Toda atualização do jogo desativa os mods. O deadloader os ativou de novo.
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
           *[other] { "" }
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
            [steam] Talvez a Steam não esteja instalada neste PC.
           *[other] A Steam ou o Deadlock não está instalado, ou a pasta do jogo foi movida.
        }
    .todo =
        { $reason ->
            [steam] Abra a Steam você mesmo e continue por lá.
           *[other] Escolha a pasta do jogo você mesmo.
        }
e3 = Outro programa alterou o gameinfo.gi, um arquivo do jogo.
    .why = Seus mods não vão carregar até o arquivo ser restaurado. O Deadlock Mod Manager costuma alterá-lo.
    .todo = Verifique os arquivos do jogo na Steam. O deadloader faz o resto.
e4 = Não dá para mostrar o catálogo.
    .why = Sua biblioteca e seus perfis continuam funcionando.
    .todo = Verifique se há uma atualização do deadloader ou tente novamente mais tarde.
e5 = O GameBanana está com problemas agora.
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
        [local_mode] O modo local está ligado, por isso o deadloader não se conecta à internet.
        [download] O mod não foi baixado.
       *[other] O deadloader não conseguiu se conectar.
    }
    .todo =
        { $reason ->
            [local_mode] Ligue o catálogo em Configurações para baixar mods.
           *[other] Verifique sua conexão com a internet e tente novamente.
        }
e7 = O arquivo baixado está corrompido.
    .todo = Baixe-o novamente.
e8 =
    { $reason ->
        [not_a_vpk] O arquivo do mod está corrompido.
       *[damaged] Não dá para extrair o arquivo compactado.
    }
    .why =
        { $reason ->
            [not_an_archive] Não é um arquivo ZIP, 7z ou RAR.
            [encrypted] Ele é protegido por senha.
            [unsupported] O deadloader não abre arquivos desse tipo.
            [not_a_vpk] O deadloader não consegue ler { $entry }.
           *[damaged] Parece que ele está corrompido.
        }
    .todo =
        { $reason ->
            [encrypted] Extraia você mesmo e adicione o arquivo .vpk com “Adicionar do seu PC”.
            [unsupported] Extraia você mesmo e adicione o arquivo .vpk com “Adicionar do seu PC”.
           *[damaged] Tente outro arquivo deste mod ou avise o autor.
        }
e9 =
    { $reason ->
        [ratio] Este arquivo compactado pode ser perigoso.
       *[other] O arquivo compactado é grande demais.
    }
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
            [ratio] { $entry } está empacotado do jeito que arquivos maliciosos costumam estar.
            [memory] { "" }
           *[other] { "" }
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
e11 = O deadloader não consegue extrair este arquivo RAR.
    .todo = Instale o 7-Zip (é gratuito) e tente novamente. O arquivo baixado foi mantido.
e12 = Espaço em disco insuficiente.
    .why =
        { $reason ->
            [space] São necessários { $needed } e só há { $available } livres.
           *[full] O disco está cheio.
        }
    .todo = Libere espaço ou exclua versões antigas de mods na Biblioteca e depois tente novamente.
e13 = Não é possível aplicar as alterações enquanto o Deadlock está em execução.
    .todo = Feche o Deadlock. O deadloader aplica as alterações logo em seguida.
e14 = Um arquivo de mod está ausente ou corrompido na biblioteca.
    .todo = Exclua o mod e instale-o de novo.
e15 = Não foi possível abrir o link.
    .why = Nenhum navegador padrão está definido no Windows.
    .todo = Copie o link e abra-o você mesmo.
e16 =
    { $reason ->
        [bad_address] O GameBanana passou um endereço que não funciona.
       *[not_listed]
            { $site ->
                [named] O deadloader não se conectou a um site desconhecido, { $host }.
               *[unnamed] O deadloader não se conectou a um site desconhecido.
            }
    }
    .todo =
        { $reason ->
            [bad_address] Tente novamente mais tarde.
           *[not_listed] Se você confia nele, permita-o em Configurações → Avançado.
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
           *[other] { "" }
        }
    .todo = Feche os outros programas e tente novamente.
e19 = Não foi possível carregar a imagem.
    .todo = Tente novamente mais tarde.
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
    .todo = Escolha outro nome, sem ponto no final e sem \ / : * ? " < > |.
e23 =
    { $kind ->
        [settings] O deadloader não consegue ler suas configurações.
        [manifest] O deadloader não consegue ler sua biblioteca.
       *[other] O deadloader não consegue ler seu arquivo { $file }.
    }
    .why =
        { $reason ->
            [newer] O arquivo foi salvo por uma versão mais recente do deadloader.
           *[damaged] O arquivo { $file } está corrompido.
        }
    .todo =
        { $reason ->
            [newer] Atualize o deadloader.
           *[damaged]
                { $kind ->
                    [settings] Por enquanto, as configurações padrão são usadas. O arquivo fica como está.
                    [manifest] Se houver um arquivo manifest.json.bak na pasta deadloader-data, feche o deadloader, exclua o manifest.json e renomeie o arquivo .bak para manifest.json.
                   *[other] Se você tem um backup, restaure o arquivo a partir dele.
                }
        }
e24 = O arquivo não está mais no GameBanana.
    .why = O autor o removeu ou substituiu.
    .todo = Abra a página do mod para escolher outro arquivo ou verifique se há atualizações do mod.
e25 = Algo deu errado do lado do GameBanana.
    .todo = Tente novamente mais tarde. Se continuar acontecendo, informe na página do deadloader no GitHub.
e26 = Não foi possível consertar a câmera desta skin.
    .todo = Atualize o mod se houver uma versão mais recente, ou deixe-o desativado. O arquivo original não mudou.
e27 = O mod não foi baixado.
    .why = Este arquivo não está disponível no GameBanana no momento.
    .todo = Tente novamente mais tarde ou escolha outro arquivo na página do mod.
internal = Algo deu errado no deadloader.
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
