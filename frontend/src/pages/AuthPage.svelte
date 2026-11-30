<script lang="ts">
  import { onMount } from 'svelte';
  import { flip } from 'svelte/animate';
  import Avatar from '../components/Avatar.svelte';
  import Icon from '../components/Icon.svelte';
  import ProgressRing from '../components/ProgressRing.svelte';
  import { api, ApiError } from '../lib/api';
  import { auth } from '../lib/auth.svelte';
  import { reducedMotion, rise, soft } from '../lib/motion';
  import { router } from '../lib/router.svelte';

  let { initialMode = 'login' }: { initialMode?: 'login' | 'register' } = $props();

  let mode = $state<'login' | 'register'>('login');
  let name = $state('');
  let email = $state('');
  let password = $state('');
  let showPassword = $state(false);
  let submitting = $state(false);
  let error = $state<string | null>(null);

  $effect(() => {
    mode = initialMode;
    error = null;
  });

  function switchMode(next: 'login' | 'register') {
    mode = next;
    error = null;
    router.navigate(next === 'login' ? '/login' : '/register', true);
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    error = null;
    submitting = true;

    try {
      const res =
        mode === 'register'
          ? await api.register(name.trim(), email.trim(), password)
          : await api.login(email.trim(), password);
      auth.setSession(res);
      router.navigate('/dashboard', true);
    } catch (err) {
      error = err instanceof ApiError ? err.message : 'Não foi possível entrar. Tente de novo.';
    } finally {
      submitting = false;
    }
  }

  // ---------- live demo card ----------
  const DEMO = ['Bruno Tavares', 'Caio Ferreira', 'Lia Nogueira', 'Diego Lins', 'Marina Costa', 'Rafa Gomes', 'Tiago Moura'];
  const CAP = 14;
  const BASE = 8;
  let joined = $state<{ id: number; name: string }[]>([]);
  let total = $state(BASE);
  let seq = 0;

  onMount(() => {
    const step = () => {
      if (total >= CAP) {
        joined = [];
        total = BASE;
        return;
      }
      const next = DEMO[seq % DEMO.length];
      seq += 1;
      joined = [{ id: seq, name: next }, ...joined].slice(0, 3);
      total += 1;
    };
    if (reducedMotion()) {
      for (let i = 0; i < 3; i++) step();
      return;
    }
    step();
    const timer = setInterval(step, 1900);
    return () => clearInterval(timer);
  });
</script>

<div class="auth">
  <section class="showcase" aria-labelledby="showcase-title">
    <div class="lights" aria-hidden="true">
      <span class="beam beam-l"></span>
      <span class="beam beam-r"></span>
      <span class="pitch"></span>
    </div>

    <div class="showcase-copy">
      <span class="eyebrow-chip"><Icon name="sparkle" size={13} /> Grátis para organizadores</span>
      <h1 id="showcase-title" class="showcase-title">A pelada da semana, organizada em um link.</h1>
      <p class="showcase-sub">
        Mande o link no grupo. A galera confirma só com o nome, a lista de espera anda sozinha e você vê quem já pagou.
      </p>
    </div>

    <div class="demo" aria-hidden="true">
      <div class="demo-head">
        <div>
          <p class="demo-title">Pelada de Quinta</p>
          <p class="demo-sub">Amanhã às 20:00, Arena Boa Viagem</p>
        </div>
        <ProgressRing value={total} max={CAP} size={52} stroke={5} tone="dark" label={false} />
      </div>
      <ul class="demo-list">
        {#each joined as j (j.id)}
          <li class="demo-row" in:rise={{ y: -14, duration: 450 }} out:soft={{ duration: 150 }} animate:flip={{ duration: 400 }}>
            <Avatar name={j.name} size={30} />
            <span class="demo-name">{j.name}</span>
            <span class="demo-tag">confirmou</span>
          </li>
        {/each}
      </ul>
      <p class="demo-foot"><strong>{total}</strong> de {CAP} confirmados</p>
    </div>
  </section>

  <section class="form-side" aria-labelledby="form-title">
    <div class="form-wrap">
      <div class="seg" role="tablist" aria-label="Acesso">
        <span class="seg-thumb" style="transform: translateX({mode === 'login' ? '0' : '100%'})"></span>
        <button type="button" role="tab" aria-selected={mode === 'login'} class="seg-btn" class:on={mode === 'login'} onclick={() => switchMode('login')}>
          Entrar
        </button>
        <button type="button" role="tab" aria-selected={mode === 'register'} class="seg-btn" class:on={mode === 'register'} onclick={() => switchMode('register')}>
          Criar conta
        </button>
      </div>

      {#key mode}
        <div class="form-head" in:rise={{ y: 6, duration: 300 }}>
          <h2 id="form-title" class="form-title">{mode === 'login' ? 'Que bom te ver de novo' : 'Comece a organizar'}</h2>
          <p class="muted">
            {mode === 'login' ? 'Entre para ver suas peladas e as listas.' : 'Só quem organiza precisa de conta. Leva 30 segundos.'}
          </p>
        </div>
      {/key}

      {#if error}
        <p class="error" role="alert" in:rise={{ y: -4, duration: 250 }}><Icon name="alert" size={16} /> {error}</p>
      {/if}

      <form class="stack" onsubmit={handleSubmit}>
        {#if mode === 'register'}
          <div class="field" in:rise={{ y: -6, duration: 300 }}>
            <label class="label" for="name">Seu nome</label>
            <input id="name" class="input" type="text" bind:value={name} required maxlength="100" autocomplete="name" placeholder="Rafael Monteiro" />
          </div>
        {/if}

        <div class="field">
          <label class="label" for="email">E-mail</label>
          <input id="email" class="input" type="email" bind:value={email} placeholder="voce@exemplo.com" required autocomplete="email" />
        </div>

        <div class="field">
          <label class="label" for="password">Senha</label>
          <div class="pw">
            <input
              id="password"
              class="input"
              type={showPassword ? 'text' : 'password'}
              bind:value={password}
              required
              minlength={mode === 'register' ? 8 : 1}
              autocomplete={mode === 'register' ? 'new-password' : 'current-password'}
              placeholder={mode === 'register' ? 'Pelo menos 8 caracteres' : ''}
            />
            <button type="button" class="pw-toggle" onclick={() => (showPassword = !showPassword)} aria-pressed={showPassword}>
              {showPassword ? 'Ocultar' : 'Mostrar'}
            </button>
          </div>
        </div>

        <button type="submit" class="btn btn-primary btn-lg btn-block" disabled={submitting}>
          {#if submitting}<span class="spinner" aria-hidden="true"></span>{/if}
          {mode === 'login' ? 'Entrar' : 'Criar conta grátis'}
        </button>
      </form>

      <p class="guest-note">
        <Icon name="users" size={16} />
        <span>Vai só jogar? Não precisa de conta: abra o link que mandaram no grupo.</span>
      </p>
    </div>
  </section>
</div>

<style>
  .auth {
    display: grid;
    gap: 1rem;
    margin-top: 0.25rem;
  }

  @media (min-width: 920px) {
    .auth {
      grid-template-columns: 1.15fr 1fr;
      gap: 1.25rem;
      min-height: min(680px, calc(100vh - 120px));
    }
  }

  /* ---------- showcase ---------- */
  .showcase {
    position: relative;
    overflow: hidden;
    isolation: isolate;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 2rem;
    padding: 1.75rem 1.5rem;
    border-radius: var(--r-hero);
    color: #fff;
    background:
      radial-gradient(120% 70% at 50% 0%, #1b3170 0%, transparent 60%),
      linear-gradient(180deg, var(--night-2), var(--night));
    box-shadow: 0 30px 60px -30px rgba(10, 21, 48, 0.7);
  }

  @media (min-width: 920px) {
    .showcase {
      padding: 2.75rem;
    }
  }

  .lights {
    position: absolute;
    inset: 0;
    z-index: -1;
    pointer-events: none;
  }

  .beam {
    position: absolute;
    top: -10%;
    width: 75%;
    height: 130%;
    background: linear-gradient(180deg, rgba(200, 225, 255, 0.22), rgba(200, 225, 255, 0.04) 55%, transparent 80%);
    filter: blur(14px);
    transform-origin: top center;
    mix-blend-mode: screen;
  }

  .beam-l {
    left: -20%;
    clip-path: polygon(20% 0, 34% 0, 100% 100%, 0 100%);
    animation: sway-l 11s ease-in-out infinite alternate;
  }

  .beam-r {
    right: -20%;
    clip-path: polygon(66% 0, 80% 0, 100% 100%, 0 100%);
    animation: sway-r 13s ease-in-out infinite alternate;
  }

  @keyframes sway-l {
    from { transform: rotate(-7deg); }
    to { transform: rotate(5deg); }
  }

  @keyframes sway-r {
    from { transform: rotate(6deg); }
    to { transform: rotate(-5deg); }
  }

  .pitch {
    position: absolute;
    left: -25%;
    right: -25%;
    bottom: -10%;
    height: 60%;
    background-image:
      linear-gradient(rgba(124, 231, 181, 0.15) 1px, transparent 1px),
      linear-gradient(90deg, rgba(124, 231, 181, 0.15) 1px, transparent 1px);
    background-size: 56px 56px;
    transform: perspective(380px) rotateX(58deg);
    transform-origin: bottom center;
    mask-image: linear-gradient(to top, #000 10%, transparent 85%);
    -webkit-mask-image: linear-gradient(to top, #000 10%, transparent 85%);
    animation: roll 18s linear infinite;
  }

  @keyframes roll {
    to { background-position: 0 56px; }
  }

  .eyebrow-chip {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    height: 28px;
    padding: 0 0.75rem;
    border-radius: 999px;
    font-size: 0.8rem;
    font-weight: 550;
    color: var(--glow);
    background: rgba(18, 183, 106, 0.14);
    box-shadow: inset 0 0 0 1px rgba(124, 231, 181, 0.3);
  }

  .showcase-title {
    margin-top: 1.1rem;
    font-size: clamp(2.2rem, 6.5vw, 3.5rem);
    font-weight: 750;
    line-height: 1;
    letter-spacing: -0.045em;
    max-width: 14ch;
    text-wrap: balance;
    background: linear-gradient(180deg, #fff 35%, rgba(255, 255, 255, 0.7));
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }

  .showcase-sub {
    margin-top: 1rem;
    max-width: 42ch;
    color: rgba(255, 255, 255, 0.66);
    font-size: 1.02rem;
  }

  .demo {
    display: none;
    width: 100%;
    max-width: 380px;
    align-self: flex-end;
    padding: 1rem;
    border-radius: 22px;
    background: rgba(255, 255, 255, 0.06);
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.1),
      0 20px 40px -20px rgba(0, 0, 0, 0.5);
    backdrop-filter: blur(14px);
    animation: float 6s ease-in-out infinite;
  }

  @media (min-width: 920px) {
    .demo {
      display: block;
    }
  }

  @keyframes float {
    50% { transform: translateY(-8px); }
  }

  .demo-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.2rem 0.25rem 0.85rem;
  }

  .demo-title {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 1.15rem;
    letter-spacing: -0.02em;
  }

  .demo-sub {
    font-size: 0.8rem;
    color: rgba(255, 255, 255, 0.55);
  }

  .demo-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    min-height: 146px;
  }

  .demo-row {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 0.45rem 0.6rem 0.45rem 0.45rem;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.07);
  }

  .demo-row:first-child {
    background: rgba(18, 183, 106, 0.16);
    box-shadow: inset 0 0 0 1px rgba(124, 231, 181, 0.3);
  }

  .demo-name {
    flex: 1;
    font-size: 0.9rem;
    font-weight: 550;
  }

  .demo-tag {
    font-size: 0.75rem;
    color: var(--glow);
  }

  .demo-foot {
    margin-top: 0.75rem;
    padding: 0 0.25rem;
    font-size: 0.85rem;
    color: rgba(255, 255, 255, 0.6);
  }

  .demo-foot strong {
    color: #fff;
  }

  /* ---------- form ---------- */
  .form-side {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 1.5rem 1.25rem;
    border-radius: var(--r-hero);
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: var(--sh-2);
  }

  @media (min-width: 920px) {
    .form-side {
      padding: 3rem;
    }
  }

  .form-wrap {
    width: 100%;
    max-width: 380px;
    display: flex;
    flex-direction: column;
    gap: 1.4rem;
  }

  .seg {
    position: relative;
    display: grid;
    grid-template-columns: 1fr 1fr;
    padding: 4px;
    border-radius: 999px;
    background: var(--surface-2);
  }

  .seg-thumb {
    position: absolute;
    top: 4px;
    bottom: 4px;
    left: 4px;
    width: calc(50% - 4px);
    border-radius: 999px;
    background: var(--surface);
    box-shadow: 0 1px 3px rgba(13, 20, 36, 0.12), 0 0 0 1px rgba(13, 20, 36, 0.04);
    transition: transform 0.4s var(--ease-spring);
  }

  .seg-btn {
    position: relative;
    z-index: 1;
    min-height: 38px;
    border: none;
    border-radius: 999px;
    background: transparent;
    font-weight: 550;
    font-size: 0.9rem;
    color: var(--ink-3);
    cursor: pointer;
    transition: color 0.25s ease;
  }

  .seg-btn.on {
    color: var(--ink);
  }

  .form-title {
    font-size: 2rem;
    letter-spacing: -0.035em;
  }

  .form-head .muted {
    margin-top: 0.4rem;
  }

  .error {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.7rem 0.9rem;
    border-radius: var(--r-ctl);
    background: var(--stop-soft);
    color: var(--stop-ink);
    font-size: 0.9rem;
  }

  .pw {
    position: relative;
  }

  .pw .input {
    padding-right: 5.5rem;
  }

  .pw-toggle {
    position: absolute;
    right: 6px;
    top: 50%;
    transform: translateY(-50%);
    height: 34px;
    padding: 0 0.7rem;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--ink-2);
    font-size: 0.82rem;
    font-weight: 550;
    cursor: pointer;
  }

  .pw-toggle:hover {
    background: var(--surface-2);
    color: var(--ink);
  }

  .guest-note {
    display: flex;
    gap: 0.6rem;
    align-items: flex-start;
    padding: 0.85rem 1rem;
    border-radius: 14px;
    background: var(--surface-2);
    font-size: 0.875rem;
    color: var(--ink-2);
  }

  .guest-note :global(svg) {
    flex: none;
    margin-top: 0.15rem;
    color: var(--ink-3);
  }
</style>
