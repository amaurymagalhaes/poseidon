# Poseidon

Proposta de produto e arquitetura · primeira versão

**Uma tarefa do T3 Code ganha uma VM própria.** Você escolhe o trabalho pelo T3, acompanha o agente, revisa o diff e recupera a mudança. O agente, a worktree, o terminal, as dependências, os testes e os servidores de desenvolvimento rodam na VM.

O objetivo é conseguir abrir duas tarefas pesadas ao mesmo tempo em um computador que mal comporta uma. Fechar o notebook deve interromper apenas a visualização enquanto a VM estiver ativa e o agente puder avançar sem intervenção.

## Como seria usar

> “Rode a correção do login e a migração do banco em paralelo, a partir do mesmo commit. Limite cada uma a duas horas. Quero revisar as duas pelo T3.”

1. Um agente com acesso à CLI resolve o commit uma vez e pede duas sessões independentes. O Poseidon mostra a origem do código, o tamanho das VMs, o prazo e a estimativa de consumo.
2. Cada sessão recebe uma VM Boat, um servidor T3 Code com identidade própria e uma cópia do repositório. O T3 cria a worktree da tarefa e inicia a conversa nela.
3. Você abre cada ambiente pelo T3. As duas tarefas podem usar a porta 3000, o próprio Postgres e versões diferentes das dependências. Um túnel por sessão dá acesso local quando necessário.
4. Você fecha o notebook. Ao voltar, reconecta ao mesmo ambiente, confere os testes no terminal da VM e pede ajustes na mesma conversa.
5. Você exporta o resultado para revisão e desliga a VM preservando o disco. Excluir a VM ou publicar uma branch exige uma ação explícita.

**Sessão** é o vínculo durável entre uma tarefa, uma VM, uma base Git, uma worktree e uma conversa principal do T3. Renomear a branch ou fechar o cliente não muda a identidade da sessão. Uma segunda conversa na mesma VM compartilha os recursos e as permissões daquela máquina.

## O que entra primeiro

| Prioridade | Recurso | Resultado esperado |
| --- | --- | --- |
| MVP | Iniciar por tarefa | Uma chamada prepara a VM, o projeto e a conversa. Repetir a mesma solicitação recupera o que já foi criado. |
| MVP | Usar o T3 de ponta a ponta | Abrir a conversa no cliente, responder, aprovar, revisar diffs e usar o terminal remoto. |
| MVP | Isolar tarefas | Uma VM por sessão, com disco, processos, portas e credenciais próprios. Nenhum build local obrigatório. |
| MVP | Trabalhar sem publicar | Partir de um commit remoto ou enviar o histórico de uma referência local autorizada, inclusive sem `origin`. |
| MVP | Controlar consumo | Ver o limite de concorrência, o prazo de parada e o consumo estimado. Consultar uma VM parada sem acordá-la. |
| MVP | Recuperar o trabalho | Exportar commits, alterações sem commit e arquivos novos selecionados. Retomar uma sessão depois de parar a VM. |
| Depois | Perfis e previews | Salvar receitas como `web` e `postgres`, abrir previews privados e reaproveitar bases preparadas sem credenciais. |
| Depois | Orquestrar conjuntos de tarefas | Distribuir uma fila com limite de VMs, executar dependências em ordem e reunir resultados por commit de base. |
| Depois | Outros provedores | Validar um segundo sandbox com o mesmo fluxo e informar quais capacidades faltam antes de criar recursos. |

## Como as peças se conectam

**No computador.** O T3 funciona como cliente do ambiente remoto. A CLI `poseidon`, escrita em [Blood](https://github.com/anomalyco/blood), guarda um índice pequeno das sessões. O Git local resolve a base e participa das transferências quando necessário. O túnel dura enquanto houver acesso. A execução remota independe de um processo residente no computador.

**Na VM.** Um usuário sem privilégios administrativos executa o servidor T3. O Poseidon prepara um checkout de base e registra o projeto. A interface de linha de comando do próprio T3 cria a worktree na VM com `t3 thread start <projeto> - --worktree <commit> --branch <ramo> --json`. A mensagem chega pela entrada padrão. Consultas e respostas usam `t3 thread show` e `t3 thread send`. A versão do T3 precisa passar por um teste de compatibilidade antes de receber a tarefa.

**Acesso pelo T3.** A primeira opção a provar é um túnel privado com portas locais estáveis por sessão, servidor T3 escutando em loopback e pareamento pelo cliente. O primeiro acesso pode exigir confirmação humana. [Conectar o cliente e vincular dois servidores T3 são operações distintas](https://t3.codes/docs/remote-access). O vínculo entre servidores só será necessário para delegação nativa entre ambientes. A CLI deve funcionar sozinha. Um atalho em [ações do T3](https://t3.codes/docs/t3-json) pode chamar o Poseidon sob demanda.

**Provedor.** O primeiro adaptador invoca a [CLI do Boat](https://docs.boat.dev/cli-reference) com saída estruturada, versão verificada e identificadores explícitos. O Poseidon precisa criar e localizar uma VM, consultar estado, executar processos, transferir arquivos, encaminhar portas, parar, retomar e excluir. Cada provedor declara se preserva disco, oferece prazo de parada e suporta acesso privado. A ausência de uma garantia exigida bloqueia a operação antes da cobrança. A integração do T3 depende dessas operações e desconhece os comandos específicos do Boat.

**Blood.** A CLI, a validação, as transições de estado e a coordenação dos comandos ficam em Blood. Começar com uma versão fixa do compilador e entregar um executável Windows x64 pré-compilado. O [suporte nativo a Windows é experimental](https://github.com/anomalyco/blood/blob/dev/docs/windows-bootstrap.md). A primeira prova cobre subprocessos, UTF-8, caminhos com espaços, escrita atômica e cancelamento. Git, Boat e T3 continuam responsáveis pelos seus protocolos e pela autenticação.

## CLI proposta para agentes

Exemplo de uma tarefa neste projeto, que ainda não possui remoto Git. Os comandos abaixo descrevem a interface a construir. O provedor padrão é o Boat. O agente usa o ID devolvido pelo plano para iniciar a sessão com o mesmo commit e os mesmos limites, mesmo se a branch local avançar.

```powershell
poseidon doctor --json
$plano = poseidon plan login --source bundle --base HEAD --size default --ttl 2h --json | ConvertFrom-Json
"Corrija o login e rode os testes." | poseidon start --plan $plano.planId --stdin --request-id login-01 --json
poseidon status login --json
poseidon wait login --timeout 5m --json
"Cubra também o caso de sessão expirada." | poseidon send login --stdin --request-id login-02 --json
poseidon wait login --timeout 5m --json
poseidon export login --json
poseidon stop login --json
poseidon resume login --ttl 1h --json
```

Essa sequência ilustra o caminho em que cada turno conclui dentro do prazo. Uma automação deve verificar a resposta de cada operação antes de prosseguir. Para acompanhar pelo T3, o usuário executa `poseidon connect login` em outro terminal e mantém o túnel aberto enquanto usa o cliente.

- `doctor` confere ferramentas, configuração e acesso. `plan` resolve a base e apresenta o que sairá da máquina, sem criar VM ou enviar arquivos. Para repositórios publicados, a origem preferencial é `--source remote` com um commit acessível pela VM. Antes de criar, `start` verifica novamente orçamento, concorrência e validade do plano.
- `start` retorna assim que a conversa começa ou há uma pendência. `list` e `status` consultam o provedor e indicam a idade da última observação do T3. O fechamento do túnel não cancela o trabalho.
- `wait` termina quando o turno acaba, há uma pergunta, a execução falha ou o prazo local se esgota. O timeout local deixa o turno em andamento. `send` volta à conversa existente. `export` exige que o agente esteja em repouso e verifica se a base e os arquivos permaneceram estáveis durante a coleta.
- `stop` preserva o disco quando o provedor oferece essa garantia. `resume` restabelece o servidor e confere os identificadores antes de permitir uma nova mensagem. `destroy` exige uma confirmação específica da sessão e um recibo de exportação atualizado.

Exemplo de resposta para um agente que precisa de intervenção humana, com identificadores ilustrativos.

```json
{
  "schemaVersion": 1,
  "sessionId": "ps_01",
  "name": "login",
  "provider": "boat",
  "machine": "running",
  "task": "needs_auth",
  "threadId": null,
  "nextAction": "connect",
  "retryable": false
}
```

Em `needs_auth`, o usuário entra no ambiente com `connect` e autentica o agente. O orquestrador repete o mesmo `start` com a mesma chave e mensagem. O Poseidon retoma o preparo da VM já reservada. Se a conversa já existir, devolve seu ID.

Em `--json`, stdout contém um único objeto, diagnósticos vão para stderr e nenhuma pergunta bloqueia o processo. Códigos propostos são `0` para sucesso da operação, `1` para falha, `2` para intervenção necessária, `3` para conflito de estado e `4` para timeout. O estado da máquina é independente do estado da tarefa. Um agente esperando uma resposta ainda pode consumir horas de VM.

## Garantias que tornam a automação confiável

### Uma solicitação, uma sessão

O índice local guarda o ID da sessão, o provedor, a conta, a VM, a base Git, o projeto, a conversa, a porta reservada, o prazo e a última exportação. Registrar a intenção antes de agir e anexar o ID da sessão à VM na própria solicitação de criação. Bloquear operações concorrentes na mesma sessão e reservar vagas por conta antes de iniciar tarefas em paralelo.

Se a criação perder a resposta, procurar a VM pelo identificador. Enquanto o resultado for incerto, bloquear outra criação. A mesma chave com argumentos diferentes gera conflito. Se não for possível saber se o T3 recebeu uma mensagem, devolver `delivery_unknown` e consultar a conversa antes de qualquer reenvio. A chave local sozinha não garante entrega única em outro sistema.

### Uma cópia de trabalho ativa

A VM é a fonte das edições durante a tarefa. Para importar uma referência local, um Git bundle pode levar todo o histórico alcançável, inclusive arquivos removidos. O plano deve informar isso e exigir a escolha explícita desse modo. A primeira versão parte de um commit existente. O plano lista mudanças locais que ficarão de fora. Uma opção posterior poderá levar um patch revisado com arquivos novos selecionados.

Na volta, importar os commits para uma referência local separada e guardar as mudanças sem commit em um pacote com patch binário e manifesto de arquivos novos. Verificar a restauração em um diretório separado, sem alterar o checkout local. A exclusão deve falhar se houver mudanças posteriores, arquivos pendentes sem decisão ou se não for possível reconfirmar o estado remoto. O recibo protege o código exportado. Conversas, bancos de desenvolvimento e arquivos ignorados ficam na VM e podem ser perdidos ao excluí-la.

### Acesso e custo por sessão

- Iniciar o Boat sem herdar segredos da conta, com `--no-env`. Usar autenticação própria do agente na VM ou credenciais temporárias restritas à tarefa. Manter a credencial de administração do Boat fora da VM. Nunca copiar o diretório pessoal ou as sessões locais do T3.
- Não publicar portas por padrão. Pareamento e login acontecem por um canal interativo privado, sem tokens em JSON, argumentos ou logs. Configurações vindas do repositório não podem ampliar permissões ou orçamento.
- Propor inicialmente duas VMs simultâneas e duas horas por sessão, ajustáveis dentro dos limites da conta. Aplicar o prazo de parada no provedor para funcionar com o computador desligado. Exibir o vencimento, permitir extensão explícita e distinguir tempo de VM de gastos com modelos.
- Uma parada pelo prazo pode interromper trabalho ativo. Após retomar, verificar o que terminou antes de reenviar uma tarefa. O [ciclo de vida do Boat](https://docs.boat.dev/llms.txt) tem retenção limitada e não garante a continuidade dos processos. O disco da VM não é um backup permanente.

## Ordem de entrega

| Etapa | Entrega | Teste para avançar |
| --- | --- | --- |
| 0 · Viabilidade | Binário Blood no Windows e uma VM de teste com T3 remoto | Parear, autenticar o agente, abrir uma worktree pelo T3, desconectar o cliente e reencontrar o mesmo diff. Medir o tempo até o primeiro turno e quantas intervenções foram necessárias. |
| 1 · Uma tarefa completa | `plan`, `start`, `connect`, `status`, `export` e `stop` | Sair de um repositório sem remoto, executar testes na VM e restaurar commits, arquivo novo e mudança binária sem tocar na branch original. |
| 2 · Automação segura | `doctor`, `list`, `send`, `wait`, `resume`, `destroy`, limites e recuperação | Duas VMs usam a mesma porta sem interferência. Perder a resposta de criação não duplica custo. Uma mudança após a exportação impede a exclusão. |
| 3 · Uso diário | Perfis, previews, ações do T3 e instruções para agentes | Um agente inicia e acompanha duas tarefas apenas pelo contrato JSON. O usuário revisa ambas no T3. Medir CPU e memória locais, minutos de VM e falhas de reconexão. |
| 4 · Portabilidade | Segundo adaptador com testes comuns | Repetir o mesmo cenário em outro provedor ou rejeitar capacidades ausentes antes de provisionar. |

O primeiro risco a resolver é a experiência de acesso. Se cada nova VM exigir vários logins, medir esse atrito antes de construir uma fila ou painel. A alternativa a testar é retomar uma sessão já autenticada do mesmo usuário e projeto, mantendo VMs distintas para tarefas simultâneas.
