<script lang="ts">
  import Icon, { type IconName } from '../components/Icon.svelte';
  import { auth } from '../lib/auth.svelte';
  import { rise, stagger } from '../lib/motion';
  import { router } from '../lib/router.svelte';

  type Topic = 'jogadores' | 'organizadores' | 'pagamentos';

  const TOPICS: { key: Topic; label: string; icon: IconName; blurb: string }[] = [
    { key: 'jogadores', label: 'Para jogadores', icon: 'users', blurb: 'Entrar, desistir e lista de espera' },
    { key: 'organizadores', label: 'Para organizadores', icon: 'ball', blurb: 'Criar, convidar e gerenciar' },
    { key: 'pagamentos', label: 'Pagamentos', icon: 'wallet', blurb: 'Como funciona o acerto' },
  ];

  const FAQ: { topic: Topic; q: string; a: string }[] = [
    {
      topic: 'jogadores',
      q: 'Preciso criar conta para entrar numa pelada?',
      a: 'Não. Abra o link que o organizador mandou, digite seu nome e pronto. Só quem organiza precisa de conta.',
    },
    {
      topic: 'jogadores',
      q: 'Como funciona a lista de espera?',
      a: 'Quando as vagas acabam, quem entra vai para a lista de espera por ordem de chegada. Se alguém desistir ou o organizador abrir mais vagas, o primeiro da fila sobe automaticamente para os confirmados.',
    },
    {
      topic: 'jogadores',
      q: 'Posso desistir depois de confirmar?',
      a: 'Pode. No link da pelada, toque em "Desistir da vaga". Sua vaga passa na hora para o primeiro da lista de espera. Se mudar de ideia, é só entrar de novo.',
    },
    {
      topic: 'jogadores',
      q: 'Abri o link em outro celular e não apareço como inscrito. Perdi a vaga?',
      a: 'Não. Sua inscrição fica guardada no navegador onde você entrou, e é isso que permite pagar ou desistir sem senha. Em outro aparelho ou numa janela anônima, você aparece na lista mas não consegue mexer na inscrição. Volte ao aparelho original ou peça ajuda a quem organiza.',
    },
    {
      topic: 'organizadores',
      q: 'Como convido a galera?',
      a: 'Cada pelada tem um link próprio. Na página da pelada, use "Copiar" ou "Enviar no WhatsApp", que já monta a mensagem com data, local e valor.',
    },
    {
      topic: 'organizadores',
      q: 'Posso mudar o número de vagas depois?',
      a: 'Sim, em "Editar". Se aumentar, a lista de espera sobe automaticamente. Só não dá para deixar menos vagas do que pessoas já confirmadas.',
    },
    {
      topic: 'organizadores',
      q: 'Qual a diferença entre encerrar e cancelar?',
      a: 'Encerre quando o jogo já aconteceu: a pelada vai para o histórico com a lista e os pagamentos. Cancele quando o jogo não vai rolar: o link avisa que a pelada foi cancelada e ninguém mais consegue entrar.',
    },
    {
      topic: 'organizadores',
      q: 'Quanto custa usar?',
      a: 'Nada. Organizar peladas é grátis, sem limite de jogos ou jogadores.',
    },
    {
      topic: 'pagamentos',
      q: 'Como o jogador paga?',
      a: 'Nesta versão o pagamento é simulado: o jogador confirmado toca em "Pagar agora" e a inscrição fica marcada como paga. Nenhum dinheiro é movimentado. Pix integrado está nos planos.',
    },
    {
      topic: 'pagamentos',
      q: 'Onde vejo quem falta pagar?',
      a: 'Na página de cada pelada, cada jogador tem a etiqueta "Pago" ou "Pendente". Em Financeiro você vê o total recebido de todas as peladas e quem ainda deve em cada uma.',
    },
  ];

  let query = $state('');
  let topic = $state<Topic | null>(null);
  let openQ = $state<string | null>(FAQ[0].q);

  const normalize = (s: string) =>
    s
      .toLowerCase()
      .normalize('NFD')
      .replace(/[̀-ͯ]/g, '');

  const results = $derived(
    FAQ.filter((f) => {
      if (topic && f.topic !== topic) return false;
      const q = normalize(query.trim());
      return !q || normalize(f.q + ' ' + f.a).includes(q);
    }),
  );

  function go(e: MouseEvent, to: string) {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
    e.preventDefault();
    router.navigate(to);
  }
</script>

<svelte:head>
  <title>Ajuda · Pelada</title>
</svelte:head>

<section class="head">
  <p class="eyebrow">Central de ajuda</p>
  <h1 class="title">Como podemos ajudar?</h1>
  <label class="search">
    <Icon name="help" size={19} />
    <span class="sr-only">Buscar na ajuda</span>
    <input type="search" placeholder="Busque por lista de espera, pagamento, vagas…" bind:value={query} />
    {#if query}
      <button type="button" class="clear" aria-label="Limpar busca" onclick={() => (query = '')}>
        <Icon name="x" size={15} />
      </button>
    {/if}
  </label>
</section>

<div class="topics">
  {#each TOPICS as t, i (t.key)}
    <button
      type="button"
      class="topic"
      class:active={topic === t.key}
      aria-pressed={topic === t.key}
      onclick={() => (topic = topic === t.key ? null : t.key)}
      in:rise={{ delay: stagger(i, 60) }}
    >
      <span class="topic-icon"><Icon name={t.icon} size={20} /></span>
      <span class="topic-label">{t.label}</span>
      <span class="topic-blurb">{t.blurb}</span>
    </button>
  {/each}
</div>

<section class="faq" aria-live="polite">
  {#if results.length === 0}
    <div class="none">
      <p class="none-title">Nada encontrado para “{query}”</p>
      <p>Tente outras palavras, como “vaga”, “desistir” ou “link”.</p>
    </div>
  {:else}
    <ul>
      {#each results as f (f.q)}
        {@const isOpen = openQ === f.q}
        <li class="item" class:open={isOpen}>
          <button type="button" class="q" aria-expanded={isOpen} onclick={() => (openQ = isOpen ? null : f.q)}>
            <span>{f.q}</span>
            <span class="plus" aria-hidden="true"><Icon name="plus" size={16} strokeWidth={2.25} /></span>
          </button>
          <div class="a-wrap">
            <div class="a"><p>{f.a}</p></div>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<section class="cta">
  <div>
    <h2>{auth.isAuthenticated ? 'Bora marcar a próxima?' : 'Organize sua primeira pelada'}</h2>
    <p>Leva menos de um minuto. A galera entra pelo link, sem cadastro.</p>
  </div>
  <a
    href={auth.isAuthenticated ? '/games/new' : '/register'}
    class="btn btn-go btn-lg"
    onclick={(e) => go(e, auth.isAuthenticated ? '/games/new' : '/register')}
  >
    {auth.isAuthenticated ? 'Nova pelada' : 'Começar grátis'}
    <Icon name="arrowUpRight" size={17} />
  </a>
</section>

<style>
  .head {
    text-align: center;
    padding: 1.5rem 0 1.75rem;
  }

  .eyebrow {
    margin: 0;
    font-size: 0.75rem;
    font-weight: 600;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--go-ink);
  }

  .title {
    margin: 0.4rem 0 1.4rem;
    font-family: var(--font-display);
    font-size: clamp(2rem, 7vw, 3rem);
    font-weight: 750;
    letter-spacing: -0.045em;
    line-height: 1.02;
  }

  .search {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    max-width: 560px;
    margin: 0 auto;
    padding: 0 0.6rem 0 1.1rem;
    height: 56px;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--line-2);
    box-shadow: var(--sh-2);
    color: var(--ink-3);
    transition:
      border-color 0.2s ease,
      box-shadow 0.2s ease;
  }

  .search:focus-within {
    border-color: var(--ink);
    box-shadow:
      0 0 0 5px rgba(13, 20, 36, 0.07),
      var(--sh-2);
  }

  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: none;
    font: inherit;
    font-size: 1rem;
    color: var(--ink);
  }

  .search input::-webkit-search-cancel-button {
    display: none;
  }

  .clear {
    display: inline-grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 50%;
    border: 0;
    background: var(--surface-2);
    color: var(--ink-2);
    cursor: pointer;
  }

  .topics {
    display: grid;
    gap: 0.6rem;
    grid-template-columns: 1fr;
  }

  @media (min-width: 620px) {
    .topics {
      grid-template-columns: repeat(3, 1fr);
    }
  }

  .topic {
    display: grid;
    grid-template-columns: auto 1fr;
    grid-template-areas:
      'icon label'
      'icon blurb';
    column-gap: 0.8rem;
    align-items: center;
    padding: 0.9rem 1rem;
    text-align: left;
    font: inherit;
    color: inherit;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--r-card);
    box-shadow: var(--sh-1);
    cursor: pointer;
    transition:
      border-color 0.2s ease,
      box-shadow 0.2s ease,
      transform 0.25s var(--ease-out);
  }

  .topic:hover {
    transform: translateY(-2px);
    box-shadow: var(--sh-2);
  }

  .topic.active {
    border-color: var(--ink);
    box-shadow: 0 0 0 1px var(--ink), var(--sh-2);
  }

  .topic-icon {
    grid-area: icon;
    display: inline-grid;
    place-items: center;
    width: 42px;
    height: 42px;
    border-radius: 13px;
    background: var(--surface-2);
    color: var(--ink-2);
    transition:
      background-color 0.2s ease,
      color 0.2s ease;
  }

  .topic.active .topic-icon {
    background: var(--ink);
    color: #fff;
  }

  .topic-label {
    grid-area: label;
    font-weight: 600;
  }

  .topic-blurb {
    grid-area: blurb;
    font-size: 0.84rem;
    color: var(--ink-3);
  }

  .faq {
    margin-top: 1.5rem;
  }

  .faq ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.5rem;
  }

  .item {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--r-card);
    transition:
      box-shadow 0.25s ease,
      border-color 0.25s ease;
  }

  .item.open {
    box-shadow: var(--sh-2);
    border-color: var(--line-2);
  }

  .q {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    width: 100%;
    padding: 1.05rem 1.2rem;
    border: 0;
    background: none;
    font: inherit;
    font-weight: 600;
    font-size: 1rem;
    color: var(--ink);
    text-align: left;
    cursor: pointer;
    border-radius: var(--r-card);
  }

  .plus {
    flex: none;
    display: inline-grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: var(--surface-2);
    color: var(--ink-2);
    transition:
      transform 0.4s var(--ease-spring),
      background-color 0.2s ease,
      color 0.2s ease;
  }

  .open .plus {
    transform: rotate(45deg);
    background: var(--ink);
    color: #fff;
  }

  .a-wrap {
    display: grid;
    grid-template-rows: 0fr;
    transition: grid-template-rows 0.35s var(--ease-out);
  }

  .open .a-wrap {
    grid-template-rows: 1fr;
  }

  .a {
    overflow: hidden;
  }

  .a p {
    margin: 0;
    padding: 0 1.2rem 1.15rem;
    color: var(--ink-2);
    line-height: 1.6;
    opacity: 0;
    transform: translateY(-4px);
    transition:
      opacity 0.3s ease,
      transform 0.35s var(--ease-out);
  }

  .open .a p {
    opacity: 1;
    transform: none;
  }

  .none {
    text-align: center;
    padding: 2.5rem 1rem;
    color: var(--ink-3);
  }

  .none p {
    margin: 0.25rem 0;
  }

  .none-title {
    color: var(--ink);
    font-weight: 600;
  }

  .cta {
    position: relative;
    overflow: hidden;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 1.25rem;
    margin-top: 2.5rem;
    padding: 1.75rem;
    border-radius: var(--r-hero);
    color: #fff;
    background:
      radial-gradient(70% 140% at 100% 0%, rgba(124, 231, 181, 0.25), transparent 60%),
      linear-gradient(160deg, var(--night-2), var(--night));
  }

  .cta h2 {
    margin: 0;
    font-family: var(--font-display);
    font-size: 1.5rem;
    font-weight: 700;
    letter-spacing: -0.03em;
  }

  .cta p {
    margin: 0.3rem 0 0;
    color: rgba(255, 255, 255, 0.7);
  }

  @media (prefers-reduced-motion: reduce) {
    .a-wrap,
    .a p,
    .plus {
      transition: none;
    }
  }
</style>
