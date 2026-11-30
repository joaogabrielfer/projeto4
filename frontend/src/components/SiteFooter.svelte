<script lang="ts">
  import { auth } from '../lib/auth.svelte';
  import { router } from '../lib/router.svelte';

  let { wide = false }: { wide?: boolean } = $props();

  const links = $derived([
    {
      title: 'Produto',
      items: [
        { href: auth.isAuthenticated ? '/dashboard' : '/', label: auth.isAuthenticated ? 'Minhas peladas' : 'Como funciona' },
        { href: auth.isAuthenticated ? '/games/new' : '/register', label: 'Criar pelada' },
        { href: auth.isAuthenticated ? '/financeiro' : '/login', label: auth.isAuthenticated ? 'Financeiro' : 'Entrar' },
      ],
    },
    {
      title: 'Suporte',
      items: [
        { href: '/ajuda', label: 'Central de ajuda' },
        { href: '/termos', label: 'Termos de uso' },
        { href: '/privacidade', label: 'Privacidade' },
      ],
    },
  ]);

  function go(e: MouseEvent, to: string) {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
    e.preventDefault();
    router.navigate(to);
  }
</script>

<footer class="footer">
  <div class="inner" class:wide>
    <div class="brand">
      <a href="/" class="word" onclick={(e) => go(e, auth.isAuthenticated ? '/dashboard' : '/')}>pelada</a>
      <p class="tag">A pelada da semana, organizada em um link.</p>
    </div>
    <nav class="cols" aria-label="Rodapé">
      {#each links as col (col.title)}
        <div class="col">
          <p class="col-title">{col.title}</p>
          <ul>
            {#each col.items as item (item.href + item.label)}
              <li><a href={item.href} onclick={(e) => go(e, item.href)}>{item.label}</a></li>
            {/each}
          </ul>
        </div>
      {/each}
    </nav>
  </div>
  <div class="inner bottom" class:wide>
    <span>© 2026 pelada. Feito para quem joga.</span>
    <span class="made">Pagamentos nesta versão são simulados.</span>
  </div>
</footer>

<style>
  .footer {
    margin-top: 5rem;
    border-top: 1px solid var(--line);
    background: var(--surface);
  }

  .inner {
    max-width: 820px;
    margin: 0 auto;
    padding: 2.25rem 1rem 1.5rem;
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 2rem;
  }

  .inner.wide {
    max-width: 1140px;
  }

  .word {
    font-family: var(--font-display);
    font-weight: 750;
    font-size: 1.3rem;
    letter-spacing: -0.045em;
    text-decoration: none;
    color: var(--ink);
  }

  .tag {
    margin: 0.35rem 0 0;
    color: var(--ink-3);
    font-size: 0.9rem;
    max-width: 26ch;
  }

  .cols {
    display: flex;
    gap: 3.5rem;
  }

  .col-title {
    margin: 0 0 0.6rem;
    font-size: 0.75rem;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--ink-3);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.45rem;
  }

  a:not(.word) {
    color: var(--ink-2);
    text-decoration: none;
    font-size: 0.92rem;
    transition: color 0.15s ease;
  }

  a:not(.word):hover {
    color: var(--ink);
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .bottom {
    padding-top: 1rem;
    padding-bottom: 2rem;
    border-top: 1px solid var(--line);
    font-size: 0.82rem;
    color: var(--ink-3);
    gap: 0.5rem 1.5rem;
  }

  @media (max-width: 520px) {
    .cols {
      gap: 2.5rem;
    }
  }
</style>
