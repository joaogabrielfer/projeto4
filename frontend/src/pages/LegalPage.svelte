<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import { router } from '../lib/router.svelte';

  let { doc }: { doc: 'terms' | 'privacy' } = $props();

  type Section = { id: string; title: string; body: string[] };

  const DOCS: Record<'terms' | 'privacy', { title: string; intro: string; sections: Section[] }> = {
    terms: {
      title: 'Termos de uso',
      intro: 'As regras do jogo para usar o pelada, escritas para serem lidas, não só aceitas.',
      sections: [
        {
          id: 'servico',
          title: 'O serviço',
          body: [
            'O pelada ajuda organizadores a montar listas de jogos amadores e compartilhar um link público onde os jogadores confirmam presença.',
            'Organizadores criam uma conta com nome, e-mail e senha. Jogadores participam informando apenas um nome.',
          ],
        },
        {
          id: 'responsabilidades',
          title: 'Responsabilidades',
          body: [
            'Quem organiza é responsável pelas informações da pelada (data, local, valor) e por combinar com o local onde o jogo acontece.',
            'Não use nomes ofensivos nem se passe por outra pessoa na lista. Organizadores podem cancelar peladas a qualquer momento.',
          ],
        },
        {
          id: 'pagamentos',
          title: 'Pagamentos',
          body: [
            'Nesta versão, o botão de pagamento é uma simulação: ele apenas marca a inscrição como paga e não movimenta dinheiro.',
            'Acertos reais entre jogadores e organizadores acontecem fora da plataforma.',
          ],
        },
        {
          id: 'disponibilidade',
          title: 'Disponibilidade',
          body: [
            'Fazemos o possível para manter o serviço no ar, mas ele é oferecido como está, sem garantia de funcionamento ininterrupto.',
          ],
        },
        {
          id: 'mudancas',
          title: 'Mudanças nestes termos',
          body: ['Se algo importante mudar, avisamos na própria plataforma antes de a mudança valer.'],
        },
      ],
    },
    privacy: {
      title: 'Privacidade',
      intro: 'Coletamos o mínimo para a pelada acontecer. Aqui está o quê, por quê e por quanto tempo.',
      sections: [
        {
          id: 'dados',
          title: 'Dados que guardamos',
          body: [
            'Organizadores: nome, e-mail e senha (guardada apenas como hash Argon2, nunca em texto).',
            'Jogadores: o nome digitado na lista, horário de entrada e status de pagamento.',
          ],
        },
        {
          id: 'token',
          title: 'Como reconhecemos seu aparelho',
          body: [
            'Ao entrar numa pelada, seu navegador recebe um código aleatório que permite pagar ou desistir sem senha. No servidor guardamos só um hash desse código, nunca o código em si.',
            'Preferências do organizador ficam salvas apenas no seu navegador.',
          ],
        },
        {
          id: 'publico',
          title: 'O que é público',
          body: [
            'Quem tem o link da pelada vê a lista de nomes confirmados e na espera, além dos detalhes do jogo. Seu e-mail nunca aparece para jogadores.',
          ],
        },
        {
          id: 'compartilhamento',
          title: 'Compartilhamento',
          body: ['Não vendemos nem compartilhamos seus dados com anunciantes. Não usamos rastreadores de terceiros.'],
        },
        {
          id: 'direitos',
          title: 'Seus direitos (LGPD)',
          body: [
            'Você pode pedir acesso, correção ou exclusão dos seus dados. Jogadores podem sair de uma lista a qualquer momento pelo próprio link.',
          ],
        },
      ],
    },
  };

  const d = $derived(DOCS[doc]);
  let active = $state('');

  $effect(() => {
    const ids = d.sections.map((s) => s.id);
    active = ids[0];
    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries.filter((e) => e.isIntersecting).sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
        if (visible[0]) active = visible[0].target.id;
      },
      { rootMargin: '-80px 0px -60% 0px' },
    );
    ids.forEach((id) => {
      const el = document.getElementById(id);
      if (el) observer.observe(el);
    });
    return () => observer.disconnect();
  });

  function jump(e: MouseEvent, id: string) {
    e.preventDefault();
    document.getElementById(id)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  function go(e: MouseEvent, to: string) {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
    e.preventDefault();
    router.navigate(to);
  }
</script>

<svelte:head>
  <title>{d.title} · Pelada</title>
</svelte:head>

<div class="switch" role="tablist" aria-label="Documentos">
  <a href="/termos" role="tab" aria-selected={doc === 'terms'} class:active={doc === 'terms'} onclick={(e) => go(e, '/termos')}>
    <Icon name="doc" size={16} /> Termos
  </a>
  <a
    href="/privacidade"
    role="tab"
    aria-selected={doc === 'privacy'}
    class:active={doc === 'privacy'}
    onclick={(e) => go(e, '/privacidade')}
  >
    <Icon name="shield" size={16} /> Privacidade
  </a>
</div>

<header class="head">
  <h1 class="page-title">{d.title}</h1>
  <p class="page-sub">{d.intro}</p>
  <p class="updated">Atualizado em 28 de novembro de 2026</p>
</header>

<div class="layout">
  <nav class="toc" aria-label="Nesta página">
    <p class="toc-title">Nesta página</p>
    {#each d.sections as s (s.id)}
      <a href="#{s.id}" class:active={active === s.id} onclick={(e) => jump(e, s.id)}>{s.title}</a>
    {/each}
  </nav>

  <article class="body card">
    {#each d.sections as s, i (s.id)}
      <section id={s.id}>
        <h2><span class="num">{String(i + 1).padStart(2, '0')}</span>{s.title}</h2>
        {#each s.body as p, j (j)}<p>{p}</p>{/each}
      </section>
    {/each}
  </article>
</div>

<style>
  .switch {
    display: inline-flex;
    padding: 4px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--line);
    margin-bottom: 1.5rem;
  }

  .switch a {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    padding: 0.45rem 0.95rem;
    border-radius: 999px;
    font-size: 0.9rem;
    font-weight: 550;
    color: var(--ink-3);
    text-decoration: none;
    transition:
      background-color 0.2s ease,
      color 0.2s ease;
  }

  .switch a.active {
    background: var(--surface);
    color: var(--ink);
    box-shadow: var(--sh-1);
  }

  .updated {
    margin: 0.75rem 0 0;
    font-size: 0.82rem;
    color: var(--ink-3);
  }

  .layout {
    display: grid;
    gap: 1.25rem;
    margin-top: 1.75rem;
  }

  .toc {
    display: none;
  }

  @media (min-width: 760px) {
    .layout {
      grid-template-columns: 190px 1fr;
      align-items: start;
    }

    .toc {
      display: flex;
      flex-direction: column;
      gap: 0.1rem;
      position: sticky;
      top: 84px;
    }
  }

  .toc-title {
    margin: 0 0 0.5rem;
    font-size: 0.72rem;
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--ink-3);
  }

  .toc a {
    position: relative;
    padding: 0.35rem 0 0.35rem 0.85rem;
    font-size: 0.9rem;
    color: var(--ink-3);
    text-decoration: none;
    border-left: 2px solid var(--line);
    transition:
      color 0.2s ease,
      border-color 0.2s ease;
  }

  .toc a:hover {
    color: var(--ink);
  }

  .toc a.active {
    color: var(--ink);
    font-weight: 550;
    border-left-color: var(--go);
  }

  .body {
    padding: 1.75rem;
  }

  section {
    scroll-margin-top: 84px;
  }

  section + section {
    margin-top: 1.75rem;
    padding-top: 1.75rem;
    border-top: 1px solid var(--line);
  }

  h2 {
    display: flex;
    align-items: baseline;
    gap: 0.6rem;
    margin: 0 0 0.6rem;
    font-family: var(--font-display);
    font-size: 1.2rem;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .num {
    font-family: var(--font-body);
    font-size: 0.78rem;
    font-weight: 600;
    color: var(--go-ink);
    font-variant-numeric: tabular-nums;
  }

  p {
    margin: 0 0 0.7rem;
    color: var(--ink-2);
    line-height: 1.65;
  }

  section p:last-child {
    margin-bottom: 0;
  }
</style>
