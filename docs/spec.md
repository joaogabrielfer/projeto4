# MVP — Aplicativo de Peladas

**Especificação técnica de implementação**  
Decisões confirmadas em 23/11/2026

## 1. Produto e escopo

A visão do negócio é facilitar a prática do esporte amador. O MVP valida o núcleo de organização de uma pelada: um organizador cria o evento, compartilha um link, jogadores entram como convidados usando apenas o nome, acompanham vagas e podem simular o pagamento.

O produto deve funcionar em celulares, sem exigir instalação nem criação de conta pelos participantes.

### Funcionalidades obrigatórias (Must Have)

- Conta e autenticação para organizadores.
- Participação de jogadores convidados apenas com nome.
- Criação, listagem, edição e cancelamento de peladas.
- Definição de nome, esporte, formato, data, horário, local, quantidade de vagas e preço.
- Geração de link compartilhável para cada pelada.
- Entrada e saída de participantes.
- Lista de confirmados e lista de espera.
- Promoção automática de participantes quando surgirem vagas.
- Botão "Simular pagamento", que confirma automaticamente o pagamento fictício do participante.
- Painel para o organizador acompanhar participantes, vagas e pagamentos simulados.

### Funcionalidades secundárias (Should Have)

- Sorteio ou formação básica de times.
- Duplicação de uma pelada para criar jogos recorrentes.
- Histórico de peladas organizadas e participadas.

### Funcionalidades opcionais (Could Have)

- Lembretes e notificações.
- Posições preferidas e necessidade de goleiros.
- Placar básico.

### Fora do MVP

- Pagamentos reais, Pix, carteiras, repasses e reembolsos.
- Marketplace de arenas e reservas em tempo real.
- Descoberta pública de partidas.
- Rede social e feed.
- Elo e rankings.
- Times permanentes.
- Vídeos de gols.
- Campeonatos.
- Aluguel ou venda de equipamentos esportivos.

---

## 2. Usuários e fluxo principal

### Organizador

É um usuário autenticado que pode:

- Criar peladas.
- Editar ou cancelar suas próprias peladas.
- Visualizar confirmados e lista de espera.
- Acompanhar o pagamento simulado dos participantes.
- Compartilhar o link da partida.

O organizador não entra automaticamente na lista de jogadores. Caso queira participar, precisa realizar sua inscrição como qualquer outro participante.

### Participante convidado

Não precisa de cadastro ou login.

Pode:

- Abrir o link de uma pelada.
- Informar seu nome.
- Confirmar participação.
- Entrar automaticamente na lista de espera quando as vagas estiverem preenchidas.
- Consultar o estado de sua inscrição.
- Cancelar sua participação.
- Simular seu próprio pagamento.

### Fluxo principal

1. O organizador acessa sua conta.
2. Cria uma pelada, informando seus detalhes.
3. O sistema gera um link exclusivo.
4. O organizador compartilha o link.
5. Os jogadores acessam o link e informam seus nomes.
6. O sistema verifica a disponibilidade de vagas.
7. O jogador entra como confirmado ou fica em espera.
8. O participante pode clicar em "Simular pagamento".
9. O sistema altera automaticamente seu status para `paid`.
10. O organizador acompanha a lista de participantes, vagas e pagamentos.

### Identificação dos convidados

Como os jogadores não possuem contas, recomenda-se utilizar um token aleatório associado a cada inscrição.

O token fica armazenado no navegador e é validado pelo servidor.

Isso permite que um participante altere ou cancele apenas sua própria inscrição.

Limitação conhecida: acessar a pelada por outro navegador ou dispositivo pode exigir nova identificação. O token não equivale a um sistema completo de autenticação.

---

## 3. Requisitos funcionais

| ID | Requisito |
|---|---|
| RF-01 | Apenas o organizador precisa criar conta e realizar login. |
| RF-02 | Convidados podem participar informando somente um nome não vazio. |
| RF-03 | O organizador pode criar uma pelada com nome, esporte, formato, data/hora, local, capacidade e preço. |
| RF-04 | Apenas o organizador pode editar ou cancelar suas peladas. |
| RF-05 | Cada pelada possui um `share_code` exclusivo para gerar seu link público. |
| RF-06 | Convidados podem entrar na pelada e visualizar sua inscrição. |
| RF-07 | Se houver vagas disponíveis, a inscrição é confirmada; caso contrário, entra na lista de espera. |
| RF-08 | As listas e contadores permanecem corretos mesmo após atualizar a página. |
| RF-09 | O convidado pode cancelar sua própria inscrição. |
| RF-10 | Quando um participante confirmado desiste, o primeiro da lista de espera é promovido automaticamente. |
| RF-11 | O participante confirmado pode simular seu pagamento pelo próprio aplicativo. |
| RF-12 | A simulação altera automaticamente o status de `pending` para `paid`. |
| RF-13 | O organizador consegue visualizar suas peladas, participantes e respectivos status. |
| RF-14 | O organizador não ocupa uma vaga automaticamente. |

---

## 4. Modelo lógico do banco de dados

O MVP utiliza três tabelas principais:

- `users`
- `games`
- `game_participants`

Não será necessário criar uma tabela `venues`, pois os dados do local estarão diretamente em `games`.

Também não será necessário criar uma conta em `users` para cada convidado.

### Tabela `users`

Representa os organizadores autenticados.

| Campo | Descrição |
|---|---|
| `id` | Chave primária |
| `name` | Nome do organizador |
| `email` | Email único |
| `password_hash` ou `auth_provider_id` | Dados de autenticação |
| `created_at` | Data de criação |

### Tabela `games`

Representa as peladas criadas.

| Campo | Descrição |
|---|---|
| `id` | Chave primária |
| `organizer_id` | FK para `users.id` |
| `name` | Nome da pelada |
| `sport` | Esporte |
| `format` | Formato ou modalidade |
| `starts_at` | Data e horário de início |
| `location_name` | Nome do local |
| `location_address` | Endereço opcional |
| `max_players` | Capacidade de participantes |
| `price` | Valor por participante |
| `status` | Estado da pelada |
| `share_code` | Código único de compartilhamento |
| `created_at` | Data de criação |

### Tabela `game_participants`

Representa as inscrições dos jogadores.

| Campo | Descrição |
|---|---|
| `id` | Chave primária |
| `game_id` | FK para `games.id` |
| `guest_name` | Nome informado pelo convidado |
| `guest_token_hash` | Hash do token secreto de participação, único |
| `status` | `confirmed`, `waiting` ou `cancelled` |
| `payment_status` | `pending` ou `paid` |
| `joined_at` | Data da inscrição |
| `updated_at` | Última atualização |

### Relacionamentos

- Um `user` pode organizar vários `games`.
- Cada `game` possui um único organizador.
- Um `game` pode possuir vários `game_participants`.
- Cada `game_participant` pertence a um único `game`.

O modelo não possui FK `user_id` em `game_participants`, porque convidados não precisam de cadastro.

Participantes diferentes podem ter o mesmo nome. A identidade de cada inscrição é determinada pelo token, não pelo nome.

---

## 5. Regras de negócio

### Capacidade

- `max_players` deve ser maior que zero.
- Somente participantes com status `confirmed` ocupam vagas.
- Não é permitido reduzir a capacidade abaixo da quantidade de participantes confirmados.
- A verificação de vagas deve ser feita pelo servidor dentro de uma transação, evitando inscrições simultâneas acima do limite.

### Entrada de participantes

- O convidado informa um nome.
- Se houver vaga, recebe status `confirmed`.
- Se não houver, recebe status `waiting`.
- Uma tentativa repetida com o mesmo token e a mesma pelada deve recuperar a inscrição existente.
- Não é possível impedir completamente inscrições duplicadas feitas em dispositivos diferentes sem identificação mais forte.

### Lista de espera

- A ordem é definida por `joined_at` e `id`.
- Quando um participante confirmado cancela, o primeiro da espera passa a `confirmed`.
- Os contadores devem ser atualizados após cada operação.

### Desistência

- Somente o participante identificado pelo token pode cancelar sua inscrição.
- Uma nova entrada após cancelamento deve seguir a disponibilidade de vagas.
- O comportamento de reentrada precisa ser testado.

### Pagamento simulado

- Toda inscrição começa com `payment_status = pending`.
- O botão "Simular pagamento" aparece para o próprio participante confirmado.
- Ao clicar, o estado muda automaticamente para `paid`.
- Não existe transação financeira.
- A interface deve informar claramente: "Simulação — nenhum valor será cobrado".

### Organizador

- Não é automaticamente inscrito na pelada.
- Pode participar realizando uma inscrição como convidado.
- Somente ele pode editar ou cancelar o evento.
- Somente ele pode consultar os dados gerenciais completos.

### Estados do evento

- `open`: aceita inscrições.
- `cancelled`: evento cancelado.
- `finished`: evento encerrado.

Eventos cancelados ou encerrados não aceitam novos participantes.

### Segurança e permissões

- Cada convidado pode modificar somente sua própria participação.
- O organizador pode modificar somente seus próprios jogos.
- Os tokens devem ser longos, aleatórios e imprevisíveis.
- O banco deve armazenar apenas os hashes dos tokens.
- Tokens de outros participantes nunca devem aparecer em listas públicas ou respostas da API.

---

## 6. Telas necessárias

### Login do organizador

- Cadastro/autenticação.
- Acesso à lista "Minhas peladas".

### Criar/editar pelada

Campos:

- Nome.
- Esporte.
- Formato.
- Data e horário.
- Nome do local.
- Endereço opcional.
- Número máximo de participantes.
- Preço.

### Página pública da pelada

Acessível pelo link compartilhável.

Deve mostrar:

- Nome e informações do jogo.
- Quantidade de vagas.
- Lista de confirmados.
- Lista de espera.
- Formulário para entrar com nome.
- Estado da própria participação.
- Botão de desistência.
- Botão de pagamento fictício.

### Painel do organizador

Deve permitir:

- Visualizar peladas criadas.
- Criar e editar jogos.
- Cancelar eventos.
- Copiar link de compartilhamento.
- Visualizar participantes e lista de espera.
- Consultar status de pagamento simulado.
- Acompanhar vagas disponíveis.

---

## 7. API sugerida

As rotas abaixo são ilustrativas e podem ser ajustadas conforme a stack escolhida.

| Método e rota | Função |
|---|---|
| `POST /games` | Criar jogo autenticado |
| `GET /me/games` | Listar jogos do organizador |
| `GET /g/:share_code` | Consultar jogo público |
| `PATCH /games/:id` | Editar ou cancelar jogo do organizador |
| `POST /g/:share_code/participants` | Criar inscrição convidada |
| `GET /g/:share_code/participants/me` | Consultar própria inscrição usando token |
| `POST /g/:share_code/participants/me/cancel` | Cancelar própria inscrição |
| `POST /g/:share_code/participants/me/mock-payment` | Simular pagamento da própria inscrição |
| `GET /games/:id/participants` | Consultar lista gerencial autenticada |

A rota de criação de participante deve devolver o token de maneira segura, uma única vez.

A identidade do convidado não pode ser verificada apenas pelo nome informado.

---

## 8. Arquitetura recomendada

Para o protótipo, recomenda-se uma aplicação web responsiva ou PWA, com backend monolítico e banco relacional PostgreSQL.

Estrutura conceitual:

```
Navegador / PWA
       |
       v
   Backend API
       |
       v
   PostgreSQL
```

O backend concentra as regras de negócio, autenticação, controle de vagas, lista de espera e pagamento simulado.

Não são necessários microserviços, infraestrutura distribuída ou um sistema financeiro completo.

---

## 9. Plano de execução

### Etapa 1 — Fundação

- Criar repositório.
- Configurar projeto e ambiente.
- Criar banco e migrações das três tabelas.
- Implementar autenticação do organizador.
- Disponibilizar uma versão acessível pelo celular.

### Etapa 2 — Peladas

- Criar jogos.
- Listar jogos do organizador.
- Editar e cancelar jogos.
- Gerar links compartilháveis.
- Criar página pública dos eventos.

### Etapa 3 — Participantes

- Permitir entrada com nome.
- Emitir token de inscrição.
- Consultar a própria inscrição.
- Implementar limite de vagas.
- Implementar lista de espera.
- Implementar desistências e promoção automática.

### Etapa 4 — Pagamento mock

- Criar botão de simulação.
- Atualizar status para `paid`.
- Persistir o estado no banco.
- Exibir pagamento simulado no painel do organizador.

### Etapa 5 — Testes e validação

Testar:

- Criação de peladas.
- Compartilhamento e abertura do link.
- Entrada sem cadastro.
- Limite máximo de participantes.
- Duas pessoas tentando ocupar a última vaga ao mesmo tempo.
- Desistência e promoção da lista de espera.
- Pagamento fictício.
- Persistência após atualizar a página.
- Restrições de acesso.
- Uso em celulares.
- Realização do fluxo sem orientação da equipe.

---

## 10. Critérios de conclusão do MVP

O MVP estará funcional quando:

1. Um organizador conseguir criar uma pelada.
2. Conseguir compartilhar seu link.
3. Convidados conseguirem participar sem criar conta.
4. O sistema respeitar a capacidade configurada.
5. A lista de espera funcionar corretamente.
6. Cancelamentos liberarem vagas e promoverem participantes.
7. Participantes conseguirem simular pagamento.
8. Os estados permanecerem salvos no banco.
9. O organizador conseguir acompanhar o evento.
10. Nenhum convidado conseguir alterar a inscrição de outra pessoa.
11. O fluxo funcionar em um navegador de celular.

---

## 11. Evidências e métricas de validação

A pesquisa exploratória teve 8 respondentes:

- 6 relataram desistências de última hora.
- 6 apontaram dificuldade na formação dos times.
- 4 citaram falta de confirmação.
- 3 citaram problemas com cobranças.

### Métricas do piloto

Acompanhar:

- Quantos organizadores conseguem criar uma pelada sem ajuda.
- Quantos convidados acessam o link.
- Quantos convidados concluem a inscrição.
- Quantas desistências ocorrem.
- Quantas vagas são preenchidas pela lista de espera.
- Quantos organizadores utilizam o sistema novamente.
- Quantos erros ou inconsistências acontecem.
- Se os usuários percebem redução de trabalho em comparação com o processo atual.

---

## 12. Decisões confirmadas e limitações

| Decisão | Situação |
|---|---|
| Convidados participam apenas com nome, sem cadastro | Confirmado |
| Local armazenado em `games`, sem tabela `venues` | Confirmado |
| Pagamento fictício confirmado automaticamente por botão | Confirmado |
| Organizador só participa se decidir entrar | Confirmado |
| Organizador possui login; convidado utiliza token | Recomendação técnica |
| Inscrição independe do pagamento fictício | Regra operacional sugerida |
| Lista de espera com promoção automática | Regra operacional sugerida |
