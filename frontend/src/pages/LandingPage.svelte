<script lang="ts">
  import { onMount } from 'svelte';
  import { flip } from 'svelte/animate';
  import { fade, fly } from 'svelte/transition';
  import Lenis from 'lenis';
  import Avatar from '../components/Avatar.svelte';
  import Icon from '../components/Icon.svelte';
  import { reducedMotion, reveal } from '../lib/motion';
  import { router } from '../lib/router.svelte';

  /* ------------------------------------------------------------------
   * Luxury GPU Scrollytelling Deck + Lenis Smooth Scroll
   *
   * Act 0 = Hero, Acts 1..5 = the 5 product chapters.
   * A single continuous virtual coordinate `stagePos` in [0, 5] drives
   * every text layer, phone entrance, and progress bar directly on the
   * GPU (translate3d + opacity) at 60/120fps:
   *  - Touch: live thumb-attached drag (capped at ±0.62 act) + elastic
   *    easeOutQuart lock onto the exact integer act.
   *  - Wheel / trackpad: capture-phase observer before Lenis with
   *    inertia cooldown so 1 gesture smoothly glides 1 act (easeInOutQuart).
   *  - Below Act 5: cleanly hands off to Lenis smooth scroll into the
   *    Final CTA and Footer.
   * ------------------------------------------------------------------ */
  const MAX = 8;
  const PRICE = 2500;
  const PLAYERS = ['Bruno Alves', 'Caio Mendes', 'Diego Rocha', 'Enzo Lima', 'Felipe Souza', 'Igor Martins', 'João Pedro', 'Lucas Ferreira'];
  const WAITING = ['Gabriel Costa', 'Henrique Dias'];

  const CHAT = [
    { who: 'Bruno', color: '#1f7a55', text: 'Lista de quinta 👇\n1. Bruno\n2. Caio\n3. Diego' },
    { who: 'Enzo', color: '#b54708', text: '4. Enzo' },
    { who: 'Felipe', color: '#3538cd', text: 'ainda tem vaga?? 👀' },
    { who: 'Caio', color: '#c11574', text: 'quem já pagou o campo?' },
    { who: 'Diego', color: '#0e7090', text: 'foi mal galera, não vou mais 😬' },
    { who: 'Bruno', color: '#1f7a55', text: 'alguém pra vaga do Diego???' },
  ];

  // Findings from the exploratory survey in docs/spec.md (8 respondents).
  const PAINS = [
    { n: 6, label: 'desistências de última hora' },
    { n: 4, label: 'falta de confirmação' },
    { n: 3, label: 'problemas com cobrança' },
  ];

  const STEPS = [
    {
      num: '00',
      short: 'Problema',
      eyebrow: 'O problema',
      title: 'A lista no grupo nunca fecha.',
      body: 'O nome some no meio das mensagens, ninguém sabe quem pagou e sempre tem alguém que desiste em cima da hora.',
    },
    {
      num: '01',
      short: 'Crie',
      eyebrow: '01 · Crie',
      title: 'Uma pelada, um link.',
      body: 'Dia, hora, local, vagas e valor. Em menos de um minuto o link está pronto para mandar no grupo.',
    },
    {
      num: '02',
      short: 'Confirme',
      eyebrow: '02 · Confirme',
      title: 'A galera entra só com o nome.',
      body: 'Sem app, sem cadastro, sem senha. Cada um abre o link no celular e garante a vaga. A contagem é sempre a verdadeira.',
    },
    {
      num: '03',
      short: 'Espera',
      eyebrow: '03 · Espera',
      title: 'Desistiu? O próximo sobe sozinho.',
      body: 'Lotou, quem chega entra na fila. Se alguém sai, a vaga passa na hora para o primeiro da espera, sem você mandar mensagem.',
    },
    {
      num: '04',
      short: 'Acerte',
      eyebrow: '04 · Acerte',
      title: 'Quem pagou, à vista.',
      body: 'Cada jogador marca o pagamento pelo próprio link e você acompanha o total. Nesta versão o pagamento é simulado.',
    },
  ];

  // Act 0 = Hero, Acts 1..5 = STEPS[0..4]
  const LAST_ACT = STEPS.length; // 5

  let deckEl = $state<HTMLElement>();
  let safeViewportEl = $state<HTMLElement>();
  let heroLayerEl = $state<HTMLElement>();
  let storySplitEl = $state<HTMLElement>();
  let narrativeStackEl = $state<HTMLElement>();
  let phoneMotionEl = $state<HTMLElement>();
  let hudEl = $state<HTMLElement>();
  let hudTabsEl = $state<HTMLElement>();
  let painsEl = $state<HTMLElement>();

  // Discrete reactive state — only changes when crossing into a new act
  let activeAct = $state(0);
  let reduced = $state(false);
  let isTouch = $state(false);
  let phoneScale = $state(1);

  // Staged beat state inside the pinned phone (always finishes cleanly per chapter)
  let chatCount = $state(CHAT.length);
  let showLinkToast = $state(false);
  let joinedCount = $state(0);
  let waitCount = $state(0);
  let promoted = $state(false);
  let paidCount = $state(0);

  // Continuous virtual coordinate: 0.0 (Hero) .. 5.0 (Act 5 / Acerte)
  let stagePos = 0;
  let animRaf = 0;
  let isAnimating = false;
  let wheelCooldownUntil = 0;
  let lenisInstance: Lenis | null = null;

  const chapter = $derived(activeAct > 0 ? activeAct - 1 : 0);

  const clamp = (v: number, min: number, max: number) => (v < min ? min : v > max ? max : v);
  const clamp01 = (v: number) => (v < 0 ? 0 : v > 1 ? 1 : v);
  const easeOutQuart = (t: number) => 1 - Math.pow(1 - clamp01(t), 4);
  const easeInOutQuart = (t: number) => (t < 0.5 ? 8 * t * t * t * t : 1 - Math.pow(-2 * t + 2, 4) / 2);

  const scene = $derived.by(() => {
    let confirmed = PLAYERS.slice(0, joinedCount);
    let waiting = WAITING.slice(0, waitCount);
    if (promoted && waiting.length > 0) {
      confirmed = [...confirmed.filter((n) => n !== 'Diego Rocha'), waiting[0]];
      waiting = waiting.slice(1);
    }
    return { confirmed, waiting, promoted, paid: paidCount };
  });

  const toast = $derived.by(() => {
    if (activeAct === 2 && showLinkToast) return { id: 'link', icon: 'link' as const, text: 'Link copiado. Manda no grupo!' };
    if (activeAct === 3 && scene.confirmed.length > 0) {
      const last = scene.confirmed[scene.confirmed.length - 1];
      return { id: 'join-' + last, icon: 'check' as const, text: `${last.split(' ')[0]} confirmou presença` };
    }
    if (activeAct === 4 && scene.promoted) return { id: 'promo', icon: 'refresh' as const, text: 'Diego saiu. Gabriel subiu da espera' };
    if (activeAct === 5 && scene.paid > 0) return { id: 'paid', icon: 'wallet' as const, text: `R$ ${(scene.paid * PRICE) / 100},00 recebidos` };
    return null;
  });

  const ringC = 2 * Math.PI * 20;

  // Whenever a story act locks in, play its phone choreography cleanly to completion.
  $effect(() => {
    const act = activeAct;
    const isReduced = reduced;
    const timers: number[] = [];
    const at = (ms: number, fn: () => void) => {
      timers.push(window.setTimeout(fn, ms));
    };

    if (isReduced) {
      chatCount = CHAT.length;
      showLinkToast = act === 2;
      joinedCount = act >= 3 ? MAX : 0;
      waitCount = act >= 4 ? WAITING.length : 0;
      promoted = act >= 4;
      paidCount = act === 5 ? MAX : 0;
      return;
    }

    if (act === 0) {
      // Pre-stage Chapter 0 softly before entering
      chatCount = 2;
      showLinkToast = false;
      joinedCount = 0;
      waitCount = 0;
      promoted = false;
      paidCount = 0;
    } else if (act === 1) {
      showLinkToast = false;
      joinedCount = 0;
      waitCount = 0;
      promoted = false;
      paidCount = 0;
      chatCount = 2;
      for (let k = 3; k <= CHAT.length; k++) {
        at((k - 2) * 145, () => (chatCount = k));
      }
    } else if (act === 2) {
      chatCount = CHAT.length;
      joinedCount = 0;
      waitCount = 0;
      promoted = false;
      paidCount = 0;
      showLinkToast = false;
      at(240, () => (showLinkToast = true));
    } else if (act === 3) {
      showLinkToast = false;
      waitCount = 0;
      promoted = false;
      paidCount = 0;
      joinedCount = 1;
      for (let k = 2; k <= MAX; k++) {
        at((k - 1) * 75, () => (joinedCount = k));
      }
    } else if (act === 4) {
      showLinkToast = false;
      joinedCount = MAX;
      paidCount = 0;
      waitCount = WAITING.length;
      promoted = false;
      at(340, () => (promoted = true));
    } else {
      showLinkToast = false;
      joinedCount = MAX;
      waitCount = WAITING.length;
      promoted = true;
      paidCount = 1;
      for (let k = 2; k <= MAX; k++) {
        at((k - 1) * 75, () => (paidCount = k));
      }
    }

    return () => timers.forEach((id) => window.clearTimeout(id));
  });

  /**
   * Renders the entire 6-act deck (Hero + 5 chapters) at any continuous
   * virtual coordinate `s` in [0, 5] using direct GPU transforms.
   */
  function renderStage(s: number) {
    if (reduced) return;

    const clamped = clamp(s, 0, LAST_ACT);
    const nearest = Math.round(clamped);
    if (nearest !== activeAct) activeAct = nearest;

    // 1. Act 0 (Hero): staggered upward parallax dissolve as s moves 0 -> 1
    if (heroLayerEl) {
      const d = clamped; // 0..1 as leaving
      const vis = clamp01(1 - d * 1.65);
      heroLayerEl.style.opacity = vis.toFixed(3);
      heroLayerEl.style.visibility = vis > 0.005 ? 'visible' : 'hidden';
      const items = heroLayerEl.children;
      const speeds = [14, 26, 36, 46, 54];
      for (let i = 0; i < items.length; i++) {
        const el = items[i] as HTMLElement;
        const dy = -d * (speeds[i] ?? 32);
        el.style.transform = `translate3d(0, ${dy.toFixed(1)}px, 0)`;
      }
    }

    // 2. Story split wrapper & Phone entrance (glides in smoothly from s = 0 -> 1, then stays pinned)
    const storyEnter = clamp01((clamped - 0.12) / 0.72);
    const storyEase = easeOutQuart(storyEnter);
    if (storySplitEl) {
      storySplitEl.style.visibility = storyEnter > 0.005 ? 'visible' : 'hidden';
    }
    if (phoneMotionEl) {
      const py = (1 - storyEase) * 44;
      const ps = 0.94 + storyEase * 0.06;
      phoneMotionEl.style.opacity = storyEase.toFixed(3);
      phoneMotionEl.style.transform = `translate3d(0, ${py.toFixed(1)}px, 0) scale(${ps.toFixed(4)})`;
    }

    // 3. Narrative acts 1..5: crisp resting state at integer `s`, silky drift between acts
    if (narrativeStackEl) {
      const acts = narrativeStackEl.children;
      for (let i = 0; i < acts.length; i++) {
        const el = acts[i] as HTMLElement;
        const actIdx = i + 1;
        const d = clamped - actIdx; // -1 (approaching) -> 0 (locked) -> +1 (leaving)
        const vis = clamp01(1 - Math.abs(d) * 1.65);
        const dy = -d * 34;
        el.style.opacity = vis.toFixed(3);
        el.style.visibility = vis > 0.005 ? 'visible' : 'hidden';
        el.style.transform = `translate3d(0, ${dy.toFixed(1)}px, 0)`;
      }
    }

    // Subtle staggered cascade for Chapter 0 survey bars (act 1)
    if (painsEl) {
      const d = clamped - 1;
      const rows = painsEl.querySelectorAll<HTMLElement>('.pain');
      rows.forEach((row, i) => {
        const local =
          d < 0
            ? easeOutQuart(clamp01((1 + d - i * 0.08) / 0.62))
            : clamp01(1 - d * 1.5);
        const ry = d < 0 ? (1 - local) * 16 : -d * 10;
        row.style.opacity = local.toFixed(3);
        row.style.transform = `translate3d(0, ${ry.toFixed(1)}px, 0)`;
      });
    }

    // 4. Precision bottom chapter HUD (appears cleanly from Act 1 onward)
    if (hudEl) {
      const hudVis = easeOutQuart(clamp01((clamped - 0.32) / 0.55));
      const hy = (1 - hudVis) * 14;
      hudEl.style.opacity = hudVis.toFixed(3);
      hudEl.style.visibility = hudVis > 0.005 ? 'visible' : 'hidden';
      hudEl.style.transform = `translate3d(0, ${hy.toFixed(1)}px, 0)`;
    }

    if (hudTabsEl) {
      const fills = hudTabsEl.querySelectorAll<HTMLElement>('.hud-fill');
      fills.forEach((fill, i) => {
        const actIdx = i + 1;
        const seg = clamp01(clamped - actIdx + 1);
        fill.style.transform = `scaleX(${seg.toFixed(4)})`;
      });
    }
  }

  function cancelAnim() {
    if (animRaf) {
      window.cancelAnimationFrame(animRaf);
      animRaf = 0;
    }
    isAnimating = false;
  }

  /**
   * Smoothly animates the deck to an exact target act index (0..5) and locks there.
   * Uses easeOutQuart when continuing from a live thumb drag, or easeInOutQuart for wheel/clicks.
   */
  function goToAct(targetIdx: number, options?: { fromDrag?: boolean; durationMs?: number }) {
    const dest = clamp(Math.round(targetIdx), 0, LAST_ACT);
    if (reduced) {
      activeAct = dest;
      return;
    }

    // If the user scrolled down into the footer and clicks something, return smoothly to top first
    if (window.scrollY > 4) {
      if (lenisInstance) {
        lenisInstance.scrollTo(0, { duration: 0.6 });
      } else {
        window.scrollTo({ top: 0, behavior: 'smooth' });
      }
    }

    cancelAnim();
    const startPos = stagePos;
    const delta = dest - startPos;
    if (Math.abs(delta) < 0.001) {
      stagePos = dest;
      renderStage(stagePos);
      return;
    }

    isAnimating = true;
    const fromDrag = options?.fromDrag ?? false;
    const baseDur = options?.durationMs ?? (fromDrag ? 680 : 820);
    const duration = Math.min(1050, baseDur + Math.max(0, Math.abs(delta) - 1) * 130);
    const startTime = performance.now();

    const step = (now: number) => {
      const t = clamp01((now - startTime) / duration);
      const eased = fromDrag ? easeOutQuart(t) : easeInOutQuart(t);
      stagePos = startPos + delta * eased;
      renderStage(stagePos);

      if (t < 1) {
        animRaf = window.requestAnimationFrame(step);
      } else {
        stagePos = dest;
        renderStage(stagePos);
        animRaf = 0;
        isAnimating = false;
      }
    };

    animRaf = window.requestAnimationFrame(step);
  }

  function scrollPastDeck() {
    if (!deckEl) return;
    const nextTop = Math.max(0, Math.round(window.scrollY + deckEl.getBoundingClientRect().bottom - 48));
    if (reduced) {
      window.scrollTo({ top: nextTop, behavior: 'auto' });
      return;
    }
    if (lenisInstance) {
      lenisInstance.scrollTo(nextTop, { duration: 0.9 });
      return;
    }
    const startY = window.scrollY;
    const dist = nextTop - startY;
    const duration = 760;
    const startTime = performance.now();
    const step = (now: number) => {
      const t = clamp01((now - startTime) / duration);
      window.scrollTo(0, startY + dist * easeInOutQuart(t));
      if (t < 1) window.requestAnimationFrame(step);
    };
    window.requestAnimationFrame(step);
  }

  function fitPhone() {
    if (!safeViewportEl) return;
    const mobile = window.innerWidth < 940;
    const h = safeViewportEl.clientHeight;
    // Leave clean room for HUD at bottom (and floating narrative card on mobile)
    const avail = mobile ? Math.max(280, h * 0.49) : Math.max(360, (h - 92) * 0.9);
    phoneScale = clamp(avail / 604, 0.48, 1);
  }

  function isOverlayOpen() {
    return Boolean(document.querySelector('dialog[open]')) || document.body.style.overflow === 'hidden';
  }

  function isInteractiveChrome(target: EventTarget | null) {
    if (!(target instanceof Element)) return false;
    return Boolean(target.closest('.topbar, .menu, dialog'));
  }

  onMount(() => {
    const mqReduced = window.matchMedia('(prefers-reduced-motion: reduce)');
    const mqCoarse = window.matchMedia('(pointer: coarse)');
    isTouch = mqCoarse.matches;

    const syncReduced = () => {
      reduced = mqReduced.matches;
      if (!reduced) {
        renderStage(stagePos);
      }
    };
    syncReduced();
    fitPhone();

    // --- 0. Lenis smooth inertial scrolling for desktop (outside the locked deck) ---
    if (!mqReduced.matches && !mqCoarse.matches) {
      lenisInstance = new Lenis({
        anchors: false,
        autoRaf: true,
        lerp: 0.075,
        respectReducedMotion: true,
        smoothWheel: true,
        syncTouch: false,
        wheelMultiplier: 1,
      });
    }

    // Track when returning to top from the Final CTA / Footer so residual
    // scroll inertia settles cleanly on Act 5 instead of immediately rewinding.
    let wasBelowDeck = window.scrollY > 4;
    let returnHoldUntil = 0;
    const onScroll = () => {
      const below = window.scrollY > 4;
      if (wasBelowDeck && !below) {
        returnHoldUntil = performance.now() + 320;
      }
      wasBelowDeck = below;
    };

    // --- 1. Luxury Touch Observer (1 swipe = 1 act, live thumb drag + elastic lock) ---
    let touchActive = false;
    let touchLockedAxis: 'none' | 'vertical' | 'horizontal' = 'none';
    let touchStartX = 0;
    let touchStartY = 0;
    let touchStartTime = 0;
    let touchBaseAct = 0;
    let lastTouchY = 0;
    let lastTouchTime = 0;
    let recentVelocity = 0; // px / ms (positive = finger moving up = next act)

    const onTouchStart = (e: TouchEvent) => {
      if (reduced || e.touches.length !== 1) return;
      if (window.scrollY > 4 || isOverlayOpen() || isInteractiveChrome(e.target)) {
        touchActive = false;
        return;
      }

      const touch = e.touches[0]!;
      touchActive = true;
      touchLockedAxis = 'none';
      touchStartX = touch.clientX;
      touchStartY = touch.clientY;
      lastTouchY = touch.clientY;
      touchStartTime = performance.now();
      lastTouchTime = touchStartTime;
      recentVelocity = 0;
      touchBaseAct = Math.round(stagePos);
    };

    const onTouchMove = (e: TouchEvent) => {
      if (!touchActive || reduced || e.touches.length !== 1) return;

      const touch = e.touches[0]!;
      const dx = touch.clientX - touchStartX;
      const dy = touchStartY - touch.clientY; // positive = swipe UP (next act)

      if (touchLockedAxis === 'none') {
        if (Math.abs(dx) < 7 && Math.abs(dy) < 7) return;
        if (Math.abs(dx) > Math.abs(dy)) {
          touchLockedAxis = 'horizontal';
          touchActive = false;
          return;
        }
        // Release cleanly to native scroll ONLY when settled at boundaries:
        // - Swiping DOWN on Act 0 (allows native pull-to-refresh)
        // - Swiping UP on Act 5 once locked (releases smoothly into Final CTA + Footer)
        if ((stagePos <= 0.04 && !isAnimating && dy < 0) || (stagePos >= LAST_ACT - 0.04 && !isAnimating && dy > 0)) {
          touchActive = false;
          return;
        }
        touchLockedAxis = 'vertical';
        cancelAnim();
      }

      if (touchLockedAxis !== 'vertical') return;
      if (e.cancelable) e.preventDefault();

      const now = performance.now();
      const dt = Math.max(1, now - lastTouchTime);
      const instantVel = (lastTouchY - touch.clientY) / dt;
      recentVelocity = recentVelocity * 0.55 + instantVel * 0.45;
      lastTouchY = touch.clientY;
      lastTouchTime = now;

      // Live tactile scrub attached to the thumb, softly capped to +-0.62 act
      // so one swipe can NEVER fly past more than 1 act.
      const vh = window.innerHeight || 844;
      const rawDeltaAct = dy / (vh * 0.42);
      const dampedDelta = Math.sign(rawDeltaAct) * Math.min(0.62, Math.abs(rawDeltaAct) * 0.85);

      stagePos = clamp(touchBaseAct + dampedDelta, 0, LAST_ACT);
      renderStage(stagePos);
    };

    const onTouchEnd = () => {
      if (!touchActive || touchLockedAxis !== 'vertical' || reduced) {
        touchActive = false;
        return;
      }
      touchActive = false;

      const dragActs = stagePos - touchBaseAct;
      const elapsed = Math.max(1, performance.now() - touchStartTime);
      const avgVel = (dragActs * (window.innerHeight || 844) * 0.42) / elapsed;
      const velocity = Math.abs(recentVelocity) > 0.08 ? recentVelocity : avgVel;

      // Gentle swipe (~12% screen) OR quick flick commits to EXACTLY +-1 act.
      let targetAct = touchBaseAct;
      if (dragActs > 0.12 || (dragActs > 0.04 && velocity > 0.28)) {
        targetAct = Math.min(LAST_ACT, touchBaseAct + 1);
      } else if (dragActs < -0.12 || (dragActs < -0.04 && velocity < -0.28)) {
        targetAct = Math.max(0, touchBaseAct - 1);
      }

      goToAct(targetAct, {
        fromDrag: true,
        durationMs: targetAct === touchBaseAct ? 420 : 680,
      });
    };

    // --- 2. Desktop Wheel / Trackpad Observer (capture phase before Lenis) ---
    let wheelDeltaAcc = 0;
    let wheelResetTimer = 0;

    const onWheel = (e: WheelEvent) => {
      if (reduced || window.scrollY > 4 || isOverlayOpen() || isInteractiveChrome(e.target)) {
        return;
      }
      if (e.ctrlKey || e.metaKey || Math.abs(e.deltaX) > Math.abs(e.deltaY)) return;

      const cur = Math.round(stagePos);
      // Let normal Lenis smooth scroll take over at boundaries once settled
      if (e.deltaY > 0 && cur >= LAST_ACT && !isAnimating) return;
      if (e.deltaY < 0 && cur <= 0 && !isAnimating) return;

      // Capture inside Acts 0..5 so one wheel/trackpad gesture glides 1 act cleanly
      e.preventDefault();
      e.stopPropagation();

      const now = performance.now();
      if (isAnimating || now < wheelCooldownUntil || now < returnHoldUntil) return;

      const unit = e.deltaMode === 1 ? 32 : e.deltaMode === 2 ? window.innerHeight : 1;
      wheelDeltaAcc += e.deltaY * unit;
      window.clearTimeout(wheelResetTimer);
      wheelResetTimer = window.setTimeout(() => {
        wheelDeltaAcc = 0;
      }, 160);

      if (Math.abs(wheelDeltaAcc) >= 24) {
        const dir = wheelDeltaAcc > 0 ? 1 : -1;
        wheelDeltaAcc = 0;
        wheelCooldownUntil = now + 760;
        goToAct(cur + dir, { fromDrag: false, durationMs: 820 });
      }
    };

    // --- 3. Keyboard navigation while inside the deck ---
    const onKeydown = (e: KeyboardEvent) => {
      if (reduced || window.scrollY > 4 || isOverlayOpen()) return;
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || (e.target as HTMLElement | null)?.isContentEditable) return;

      const cur = Math.round(stagePos);
      if (e.key === 'ArrowDown' || e.key === 'PageDown') {
        if (cur < LAST_ACT) {
          e.preventDefault();
          goToAct(cur + 1);
        }
      } else if (e.key === 'ArrowUp' || e.key === 'PageUp') {
        if (cur > 0) {
          e.preventDefault();
          goToAct(cur - 1);
        }
      }
    };

    window.addEventListener('wheel', onWheel, { passive: false, capture: true });
    window.addEventListener('scroll', onScroll, { passive: true });
    window.addEventListener('resize', fitPhone);
    window.addEventListener('touchstart', onTouchStart, { passive: true });
    window.addEventListener('touchmove', onTouchMove, { passive: false });
    window.addEventListener('touchend', onTouchEnd, { passive: true });
    window.addEventListener('touchcancel', onTouchEnd, { passive: true });
    window.addEventListener('keydown', onKeydown);
    mqReduced.addEventListener('change', syncReduced);

    return () => {
      cancelAnim();
      window.clearTimeout(wheelResetTimer);
      lenisInstance?.destroy();
      lenisInstance = null;
      window.removeEventListener('wheel', onWheel, { capture: true });
      window.removeEventListener('scroll', onScroll);
      window.removeEventListener('resize', fitPhone);
      window.removeEventListener('touchstart', onTouchStart);
      window.removeEventListener('touchmove', onTouchMove);
      window.removeEventListener('touchend', onTouchEnd);
      window.removeEventListener('touchcancel', onTouchEnd);
      window.removeEventListener('keydown', onKeydown);
      mqReduced.removeEventListener('change', syncReduced);
    };
  });

  const d = (ms: number) => (reduced || reducedMotion() ? 0 : ms);

  function go(e: MouseEvent, to: string) {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
    e.preventDefault();
    router.navigate(to);
  }

  function toStory(e: MouseEvent) {
    e.preventDefault();
    if (reduced) {
      document.getElementById('historia')?.scrollIntoView({ behavior: 'auto' });
      return;
    }
    goToAct(1);
  }
</script>

<svelte:head>
  <title>pelada · A pelada da semana, organizada em um link</title>
</svelte:head>

<!-- ---------------- Pinned GPU Scrollytelling Deck (Hero + 5 Chapters) ---------------- -->
<section
  class="story-deck"
  class:is-reduced={reduced}
  bind:this={deckEl}
  aria-label="Apresentação e como funciona"
>
  <div class="story-safe-viewport" bind:this={safeViewportEl}>
    <!-- ACT 0: Hero -->
    <div
      class="hero-layer"
      class:is-active={reduced || activeAct === 0}
      bind:this={heroLayerEl}
      inert={!reduced && activeAct !== 0 ? true : undefined}
    >
      <span class="chip"><span class="chip-dot"></span> Grátis para organizadores</span>
      <h1 class="h1">A pelada da semana,<br /><span class="accent">organizada em um link.</span></h1>
      <p class="lede">Crie o jogo, mande o link no grupo e a galera confirma em segundos. Sem app e sem cadastro para quem joga.</p>
      <div class="ctas">
        <a href="/register" class="btn btn-primary btn-lg" onclick={(e) => go(e, '/register')}>
          Criar minha pelada <Icon name="arrowUpRight" size={17} />
        </a>
        <a href="/login" class="btn btn-secondary btn-lg" onclick={(e) => go(e, '/login')}>Entrar</a>
      </div>
      <a href="#historia" class="cue" onclick={toStory}>
        {isTouch ? 'Deslize para ver como funciona' : 'Veja como funciona'}
        <span class="cue-arrow"><Icon name="chevronDown" size={16} strokeWidth={2.25} /></span>
      </a>
    </div>

    <!-- ACTS 1..5: Story Split (Narrative + Pinned Phone) -->
    <div id="historia" class="story-split" bind:this={storySplitEl}>
      <!-- Pinned Phone -->
      <div class="phone-stage" aria-hidden="true">
        <div class="phone-motion" bind:this={phoneMotionEl}>
          <div class="phone-wrap" style="--scale: {phoneScale};">
            <div class="phone">
              <div class="notch"></div>

              {#if chapter === 0}
                <!-- Chapter 0: the group chat chaos -->
                <div class="screen chat" transition:fade={{ duration: d(240) }}>
                  <div class="chat-head">
                    <span class="chat-avatar">⚽</span>
                    <span class="chat-meta">
                      <strong>Pelada de Quinta</strong>
                      <span>Bruno, Caio, Diego e mais 20</span>
                    </span>
                  </div>
                  <div class="chat-body">
                    {#each CHAT.slice(0, chatCount) as m, i (i)}
                      <div class="bubble" in:fly={{ y: 12, duration: d(280) }}>
                        <span class="bubble-who" style="color: {m.color}">{m.who}</span>
                        <span class="bubble-text">{m.text}</span>
                      </div>
                    {/each}
                  </div>
                </div>
              {:else}
                <!-- Chapters 1-4: the product -->
                <div class="screen app" transition:fade={{ duration: d(240) }}>
                  <div class="app-card">
                    <span class="app-live"><span class="live-dot"></span>Inscrições abertas</span>
                    <span class="app-title">Pelada de Quinta</span>
                    <span class="app-when">Amanhã às 20:00 · Arena Boa Vista</span>
                    <span class="app-ring">
                      <svg viewBox="0 0 48 48" width="52" height="52">
                        <circle cx="24" cy="24" r="20" class="ring-bg" />
                        <circle
                          cx="24"
                          cy="24"
                          r="20"
                          class="ring-fg"
                          class:full={scene.confirmed.length >= MAX}
                          stroke-dasharray={ringC}
                          stroke-dashoffset={ringC * (1 - scene.confirmed.length / MAX)}
                        />
                      </svg>
                      <span class="ring-num">{scene.confirmed.length}<small>/{MAX}</small></span>
                    </span>
                  </div>

                  <div class="list-head">
                    <span>Confirmados</span>
                    {#if chapter === 4}
                      <span class="paid-sum" in:fade={{ duration: d(200) }}>{scene.paid}/{MAX} pagos</span>
                    {/if}
                  </div>
                  <ul class="rows">
                    {#each scene.confirmed as name, i (name)}
                      <li
                        class="row"
                        class:row-promoted={scene.promoted && name === 'Gabriel Costa' && chapter === 3}
                        animate:flip={{ duration: d(420) }}
                        in:fly={{ x: -14, duration: d(300) }}
                        out:fade={{ duration: d(120) }}
                      >
                        <Avatar {name} size={22} />
                        <span class="row-name">{name}</span>
                        {#if chapter === 4}
                          <span class="mini-pill" class:paid={i < scene.paid}>{i < scene.paid ? 'Pago' : 'Pendente'}</span>
                        {/if}
                      </li>
                    {/each}
                    {#each Array(Math.max(0, MAX - scene.confirmed.length)) as _, i (i)}
                      <li class="row row-empty">Vaga livre</li>
                    {/each}
                  </ul>

                  {#if scene.waiting.length > 0}
                    <div class="list-head wait-head" transition:fade={{ duration: d(200) }}>Lista de espera</div>
                    <ul class="rows">
                      {#each scene.waiting as name, i (name)}
                        <li class="row row-wait" animate:flip={{ duration: d(420) }} in:fly={{ y: 10, duration: d(280) }} out:fade={{ duration: d(140) }}>
                          <span class="wait-pos">{i + 1}º</span>
                          <Avatar {name} size={22} />
                          <span class="row-name">{name}</span>
                        </li>
                      {/each}
                    </ul>
                  {/if}

                  {#key toast?.id}
                    {#if toast}
                      <div class="ptoast" in:fly={{ y: 16, duration: d(300) }} out:fade={{ duration: d(120) }}>
                        <span class="ptoast-icon"><Icon name={toast.icon} size={12} strokeWidth={2.75} /></span>
                        {toast.text}
                      </div>
                    {/if}
                  {/key}
                </div>
              {/if}
            </div>
          </div>
        </div>
      </div>

      <!-- Narrative Acts stacked in place (GPU crossfade + parallax drift) -->
      <div class="narrative-stack" bind:this={narrativeStackEl}>
        {#each STEPS as s, i (i)}
          {@const actIdx = i + 1}
          <article
            class="step"
            class:is-active={reduced || activeAct === actIdx}
            inert={!reduced && activeAct !== actIdx ? true : undefined}
          >
            <div class="step-card">
              <p class="eyebrow">{s.eyebrow}</p>
              <h2 class="h2">{s.title}</h2>
              <p class="body">{s.body}</p>
              {#if i === 0}
                <div class="pains" bind:this={painsEl}>
                  <p class="pains-title">Ouvimos 8 pessoas que organizam pelada:</p>
                  {#each PAINS as p (p.label)}
                    <div class="pain">
                      <span class="pain-n">{p.n} de 8</span>
                      <span class="pain-bar"><span style="transform: scaleX({p.n / 8});"></span></span>
                      <span class="pain-label">{p.label}</span>
                    </div>
                  {/each}
                </div>
              {/if}
              {#if i === STEPS.length - 1 && !reduced}
                <button type="button" class="continue-cue" onclick={scrollPastDeck}>
                  <span class="continue-line" aria-hidden="true"></span>
                  <span>Continuar</span>
                  <Icon name="chevronDown" size={14} strokeWidth={2.25} />
                </button>
              {/if}
            </div>
          </article>
        {/each}
      </div>
    </div>

    <!-- Minimalist precision bottom chapter HUD (visible in Acts 1..5) -->
    {#if !reduced}
      <nav class="story-hud" bind:this={hudEl} aria-label="Etapas da demonstração">
        <div class="hud-tabs" role="tablist" bind:this={hudTabsEl}>
          {#each STEPS as s, i (s.num)}
            {@const actIdx = i + 1}
            <button
              type="button"
              role="tab"
              class="hud-tab"
              class:is-current={activeAct === actIdx}
              aria-selected={activeAct === actIdx}
              aria-label={`Etapa ${i + 1}: ${s.eyebrow}`}
              onclick={() => goToAct(actIdx)}
            >
              <span class="hud-bar" aria-hidden="true">
                <span class="hud-fill"></span>
              </span>
              <span class="hud-meta">
                <span class="hud-num">{s.num}</span>
                <span class="hud-label">{s.short}</span>
              </span>
            </button>
          {/each}
        </div>
      </nav>
    {/if}
  </div>
</section>

<!-- ---------------- Final CTA ---------------- -->
<section class="final" use:reveal>
  <h2>Sua próxima pelada começa aqui.</h2>
  <p>Grátis, sem limite de jogos. Em um minuto o link está no grupo.</p>
  <div class="ctas">
    <a href="/register" class="btn btn-go btn-lg" onclick={(e) => go(e, '/register')}>
      Começar grátis <Icon name="arrowUpRight" size={17} />
    </a>
  </div>
</section>

<style>
  /* ---------- Deck container (single full-viewport GPU stage) ---------- */
  .story-deck {
    position: relative;
    margin-top: -1.25rem;
    /* Full large viewport + bottom safe-area so iOS Safari's floating bar
       never reveals the Final CTA peeking underneath the scrollytelling stage. */
    height: calc(100vh - 63px);
    height: calc(100lvh - 63px + env(safe-area-inset-bottom, 0px));
    min-height: calc(100dvh - 63px);
    overflow: hidden;
    overscroll-behavior-y: contain;
    contain: layout style;
  }

  .story-safe-viewport {
    position: relative;
    width: 100%;
    height: calc(100svh - 63px);
    max-height: 100%;
  }

  /* ---------- Act 0: Hero ---------- */
  .hero-layer {
    position: absolute;
    inset: 0;
    z-index: 2;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 1.5rem 0 2.5rem;
    pointer-events: none;
    will-change: opacity;
  }

  .hero-layer.is-active {
    pointer-events: auto;
  }

  .hero-layer > * {
    will-change: transform;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.35rem 0.85rem;
    border-radius: 999px;
    font-size: 0.82rem;
    font-weight: 550;
    color: var(--ink-2);
    background: rgba(255, 255, 255, 0.7);
    border: 1px solid var(--line);
    box-shadow: var(--sh-1);
    animation: enter 0.6s var(--ease-out) both;
  }

  .chip-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--go);
    box-shadow: 0 0 0 3px var(--go-soft);
  }

  .h1 {
    margin: 1.4rem 0 1.1rem;
    font-family: var(--font-display);
    font-size: clamp(2.5rem, 8vw, 4.6rem);
    font-weight: 780;
    letter-spacing: -0.05em;
    line-height: 1;
    text-wrap: balance;
    animation: enter 0.7s 0.06s var(--ease-out) both;
  }

  .accent {
    display: inline-block;
    text-wrap: balance;
    background: linear-gradient(100deg, var(--night-2) 10%, #1f7a55 60%, var(--go) 100%);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }

  .lede {
    margin: 0;
    max-width: 44ch;
    font-size: 1.12rem;
    line-height: 1.6;
    color: var(--ink-2);
    animation: enter 0.7s 0.12s var(--ease-out) both;
  }

  .ctas {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 0.6rem;
    margin-top: 2rem;
    animation: enter 0.7s 0.18s var(--ease-out) both;
  }

  .cue {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    gap: 0.4rem;
    margin-top: clamp(2rem, 8vh, 4.5rem);
    font-size: 0.85rem;
    font-weight: 500;
    color: var(--ink-3);
    text-decoration: none;
    animation: enter 0.7s 0.3s var(--ease-out) both;
  }

  .cue:hover {
    color: var(--ink);
  }

  .cue-arrow {
    display: inline-grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    border: 1px solid var(--line-2);
    background: var(--surface);
    animation: bob 2s ease-in-out infinite;
  }

  @keyframes bob {
    50% {
      transform: translateY(5px);
    }
  }

  @keyframes enter {
    from {
      opacity: 0;
      transform: translateY(14px);
    }
  }

  /* ---------- Acts 1..5: Story Split ---------- */
  /* Mobile: phone anchored in upper half, frosted narrative card in lower half above HUD. */
  .story-split {
    position: absolute;
    inset: 0;
    z-index: 1;
    visibility: hidden;
    display: flex;
    flex-direction: column;
    padding-bottom: calc(58px + env(safe-area-inset-bottom, 0px));
  }

  .phone-stage {
    position: relative;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding-top: 0.5rem;
    flex: 1 1 auto;
    min-height: 0;
    pointer-events: none;
  }

  .phone-motion {
    opacity: 0;
    will-change: transform, opacity;
  }

  .phone-wrap {
    transform: scale(var(--scale));
    transform-origin: top center;
  }

  .narrative-stack {
    position: relative;
    z-index: 2;
    display: grid;
    align-items: end;
    margin-top: -4.5rem;
    padding-bottom: 0.5rem;
    pointer-events: none;
  }

  .step {
    grid-area: 1 / 1;
    opacity: 0;
    visibility: hidden;
    pointer-events: none;
    will-change: transform, opacity;
  }

  .step.is-active {
    pointer-events: auto;
  }

  .step-card {
    width: 100%;
    padding: 1rem 1.1rem;
    background: rgba(255, 255, 255, 0.94);
    -webkit-backdrop-filter: blur(12px);
    backdrop-filter: blur(12px);
    border: 1px solid var(--line);
    border-radius: var(--r-card);
    box-shadow: var(--sh-3);
  }

  /* Desktop: narrative centered on the left, phone pinned on the right. */
  @media (min-width: 940px) {
    .story-split {
      display: grid;
      grid-template-columns: 1fr 1fr;
      grid-template-areas: 'narrative phone';
      align-items: center;
      column-gap: 4rem;
      padding-bottom: 74px;
    }

    .narrative-stack {
      grid-area: narrative;
      align-items: center;
      margin-top: 0;
      padding-bottom: 0;
    }

    .phone-stage {
      grid-area: phone;
      align-items: center;
      padding-top: 0;
      height: 100%;
    }

    .phone-wrap {
      transform-origin: center;
    }

    .step-card {
      max-width: 30rem;
      padding: 0;
      background: none;
      -webkit-backdrop-filter: none;
      backdrop-filter: none;
      border: 0;
      box-shadow: none;
    }
  }

  .eyebrow {
    margin: 0;
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--go-ink);
  }

  .h2 {
    margin: 0.45rem 0 0.6rem;
    font-family: var(--font-display);
    font-size: clamp(1.55rem, 4.2vw, 2.6rem);
    font-weight: 750;
    letter-spacing: -0.045em;
    line-height: 1.04;
    text-wrap: balance;
  }

  .body {
    margin: 0;
    font-size: 0.95rem;
    line-height: 1.6;
    color: var(--ink-2);
  }

  @media (min-width: 940px) {
    .body {
      font-size: 1.1rem;
    }
  }

  .pains {
    margin-top: 0.9rem;
    display: grid;
    gap: 0.5rem;
  }

  .pains-title {
    margin: 0 0 0.1rem;
    font-size: 0.82rem;
    color: var(--ink-3);
  }

  .pain {
    display: grid;
    grid-template-columns: 3.4rem 4rem 1fr;
    align-items: center;
    gap: 0.7rem;
    font-size: 0.88rem;
    will-change: transform, opacity;
  }

  .pain-n {
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }

  .pain-bar {
    height: 6px;
    border-radius: 999px;
    background: var(--surface-2);
    box-shadow: inset 0 0 0 1px var(--line);
    overflow: hidden;
  }

  .pain-bar span {
    display: block;
    height: 100%;
    background: var(--ink);
    border-radius: inherit;
    transform-origin: left;
  }

  .pain-label {
    color: var(--ink-2);
  }

  .continue-cue {
    display: inline-flex;
    align-items: center;
    gap: 0.55rem;
    margin-top: 1.25rem;
    padding: 0.35rem 0;
    border: 0;
    background: transparent;
    font-size: 0.82rem;
    font-weight: 600;
    color: var(--ink-2);
    cursor: pointer;
    transition: color 0.18s ease;
  }

  .continue-cue:hover {
    color: var(--ink);
  }

  .continue-line {
    width: 22px;
    height: 2px;
    border-radius: 2px;
    background: var(--go);
  }

  /* ---------- Minimalist Precision Bottom HUD ---------- */
  .story-hud {
    position: absolute;
    left: 0;
    right: 0;
    bottom: max(10px, env(safe-area-inset-bottom, 0px));
    z-index: 4;
    opacity: 0;
    visibility: hidden;
    pointer-events: none;
    will-change: transform, opacity;
  }

  .hud-tabs {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 8px;
    max-width: 540px;
    margin: 0 auto;
    pointer-events: auto;
  }

  @media (min-width: 940px) {
    .hud-tabs {
      margin: 0;
    }
  }

  .hud-tab {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 5px;
    min-height: 40px;
    padding: 6px 2px;
    border: 0;
    background: transparent;
    color: var(--ink-3);
    text-align: left;
    cursor: pointer;
    transition: color 0.2s ease;
  }

  .hud-tab.is-current,
  .hud-tab:hover {
    color: var(--ink);
  }

  .hud-bar {
    display: block;
    width: 100%;
    height: 3px;
    border-radius: 999px;
    background: var(--line-2);
    overflow: hidden;
  }

  .hud-fill {
    display: block;
    width: 100%;
    height: 100%;
    background: var(--ink);
    transform-origin: left center;
    transform: scaleX(0);
    will-change: transform;
  }

  .hud-tab.is-current .hud-fill {
    background: var(--go-ink);
  }

  .hud-meta {
    display: none;
    align-items: center;
    gap: 5px;
    font-size: 0.72rem;
    font-weight: 600;
  }

  @media (min-width: 520px) {
    .hud-meta {
      display: flex;
    }
  }

  .hud-num {
    font-family: var(--font-display);
    font-size: 0.66rem;
    color: var(--go-ink);
  }

  .hud-label {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* ---------- Phone ---------- */
  .phone {
    position: relative;
    width: 290px;
    height: 600px;
    border-radius: 46px;
    background: #0b1222;
    box-shadow:
      0 0 0 6px #e4e7ec,
      0 40px 80px -30px rgba(13, 20, 36, 0.45);
  }

  .notch {
    position: absolute;
    z-index: 3;
    top: 20px;
    left: 50%;
    width: 84px;
    height: 22px;
    margin-left: -42px;
    border-radius: 999px;
    background: #0b1222;
  }

  .screen {
    position: absolute;
    inset: 9px;
    overflow: hidden;
    border-radius: 38px;
  }

  /* Chat */
  .chat {
    display: flex;
    flex-direction: column;
    background: #efeae2;
  }

  .chat-head {
    display: flex;
    align-items: center;
    gap: 0.55rem;
    padding: 46px 14px 10px;
    background: #f7f5f2;
    border-bottom: 1px solid #e3ddd4;
  }

  .chat-avatar {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    background: #d9fdd3;
    font-size: 16px;
  }

  .chat-meta {
    display: flex;
    flex-direction: column;
    line-height: 1.25;
    font-size: 12px;
    color: #667085;
  }

  .chat-meta strong {
    font-size: 13.5px;
    color: #101828;
  }

  .chat-body {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    gap: 6px;
    padding: 12px;
  }

  .bubble {
    align-self: flex-start;
    max-width: 82%;
    display: flex;
    flex-direction: column;
    padding: 6px 9px 7px;
    border-radius: 3px 12px 12px 12px;
    background: #fff;
    box-shadow: 0 1px 1px rgba(0, 0, 0, 0.08);
    font-size: 12.5px;
    line-height: 1.4;
    color: #101828;
  }

  .bubble-who {
    font-size: 11.5px;
    font-weight: 650;
  }

  .bubble-text {
    white-space: pre-line;
  }

  /* App */
  .app {
    display: flex;
    flex-direction: column;
    padding: 50px 12px 12px;
    background: var(--bg);
  }

  .app-card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 14px;
    border-radius: 20px;
    color: #fff;
    background:
      radial-gradient(120% 80% at 50% 0%, #1b3170 0%, transparent 60%),
      linear-gradient(180deg, var(--night-2), var(--night));
    animation: card-in 0.5s var(--ease-out) both;
  }

  @keyframes card-in {
    from {
      opacity: 0;
      transform: translateY(10px) scale(0.97);
    }
  }

  .app-live {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 10px;
    font-weight: 600;
    color: var(--glow);
  }

  .live-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--glow);
    animation: pulse 1.8s ease-out infinite;
  }

  @keyframes pulse {
    0% {
      box-shadow: 0 0 0 0 rgba(124, 231, 181, 0.6);
    }
    100% {
      box-shadow: 0 0 0 7px rgba(124, 231, 181, 0);
    }
  }

  .app-title {
    margin-top: 2px;
    font-family: var(--font-display);
    font-size: 19px;
    font-weight: 750;
    letter-spacing: -0.03em;
  }

  .app-when {
    font-size: 11px;
    color: rgba(255, 255, 255, 0.7);
  }

  .app-ring {
    position: absolute;
    right: 12px;
    top: 50%;
    transform: translateY(-50%);
    display: grid;
    place-items: center;
  }

  .app-ring svg {
    transform: rotate(-90deg);
  }

  .ring-bg {
    fill: none;
    stroke: rgba(255, 255, 255, 0.12);
    stroke-width: 5;
  }

  .ring-fg {
    fill: none;
    stroke: var(--glow);
    stroke-width: 5;
    stroke-linecap: round;
    transition:
      stroke-dashoffset 0.45s var(--ease-out),
      stroke 0.3s ease;
  }

  .ring-fg.full {
    stroke: #fdb022;
  }

  .ring-num {
    position: absolute;
    font-size: 14px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .ring-num small {
    font-size: 9px;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.55);
  }

  .list-head {
    display: flex;
    justify-content: space-between;
    margin: 12px 4px 6px;
    font-size: 11px;
    font-weight: 650;
    color: var(--ink-2);
  }

  .wait-head {
    color: var(--wait-ink);
  }

  .paid-sum {
    color: var(--go-ink);
  }

  .rows {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 4px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    padding: 0 8px 0 4px;
    border-radius: 10px;
    background: var(--surface);
    border: 1px solid var(--line);
    font-size: 11.5px;
    font-weight: 550;
    transition:
      background-color 0.4s ease,
      border-color 0.4s ease;
  }

  .row-name {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .row-empty {
    justify-content: center;
    background: transparent;
    border-style: dashed;
    color: var(--ink-3);
    font-weight: 500;
  }

  .row-promoted {
    background: var(--go-soft);
    border-color: rgba(18, 183, 106, 0.4);
  }

  .row-wait {
    background: var(--wait-soft);
    border-color: rgba(247, 144, 9, 0.3);
  }

  .wait-pos {
    width: 18px;
    text-align: center;
    font-size: 10.5px;
    font-weight: 700;
    color: var(--wait-ink);
  }

  .mini-pill {
    padding: 2px 7px;
    border-radius: 999px;
    font-size: 9.5px;
    font-weight: 650;
    color: var(--wait-ink);
    background: var(--wait-soft);
    transition:
      background-color 0.3s ease,
      color 0.3s ease;
  }

  .mini-pill.paid {
    color: var(--go-ink);
    background: var(--go-soft);
  }

  .ptoast {
    position: absolute;
    left: 50%;
    bottom: 14px;
    translate: -50% 0;
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 7px 12px 7px 7px;
    border-radius: 999px;
    background: var(--ink);
    color: #fff;
    font-size: 11.5px;
    font-weight: 550;
    white-space: nowrap;
    box-shadow: 0 10px 24px -10px rgba(13, 20, 36, 0.6);
  }

  .ptoast-icon {
    display: inline-grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: var(--go);
  }

  /* ---------- Final CTA ---------- */
  .final {
    margin-top: 4rem;
    padding: 4rem 1.5rem;
    text-align: center;
    border-radius: var(--r-hero);
    color: #fff;
    background:
      radial-gradient(60% 80% at 50% 0%, #1b3170 0%, transparent 70%),
      linear-gradient(180deg, var(--night-2), var(--night));
  }

  .final h2 {
    margin: 0;
    font-family: var(--font-display);
    font-size: clamp(2rem, 6vw, 3.1rem);
    font-weight: 780;
    letter-spacing: -0.045em;
    line-height: 1.02;
    text-wrap: balance;
  }

  .final p {
    margin: 0.75rem auto 0;
    max-width: 40ch;
    color: rgba(255, 255, 255, 0.72);
  }

  .final .ctas {
    animation: none;
  }

  /* ---------- Reduced motion: graceful static vertical stack ---------- */
  .story-deck.is-reduced {
    height: auto;
    min-height: 0;
    overflow: visible;
    contain: none;
  }

  .story-deck.is-reduced .story-safe-viewport {
    height: auto;
    max-height: none;
  }

  .story-deck.is-reduced .hero-layer,
  .story-deck.is-reduced .story-split {
    position: relative;
    inset: auto;
    visibility: visible !important;
    opacity: 1 !important;
    pointer-events: auto;
    padding-bottom: 2rem;
  }

  .story-deck.is-reduced .hero-layer {
    min-height: 60vh;
  }

  .story-deck.is-reduced .phone-motion {
    opacity: 1 !important;
    transform: none !important;
  }

  .story-deck.is-reduced .narrative-stack {
    display: flex;
    flex-direction: column;
    gap: 2.25rem;
    margin-top: 1.5rem;
  }

  .story-deck.is-reduced .step {
    position: relative;
    opacity: 1 !important;
    visibility: visible !important;
    transform: none !important;
    pointer-events: auto;
  }

  .story-deck.is-reduced .pain {
    opacity: 1 !important;
    transform: none !important;
  }

  @media (prefers-reduced-motion: reduce) {
    .chip,
    .h1,
    .lede,
    .ctas,
    .cue,
    .cue-arrow,
    .app-card,
    .live-dot {
      animation: none;
    }

    .ring-fg {
      transition: none;
    }
  }
</style>
