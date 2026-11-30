import { cubicOut } from 'svelte/easing';
import { fade, fly, scale, type FadeParams, type FlyParams, type ScaleParams } from 'svelte/transition';

export const reducedMotion = (): boolean =>
  typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;

/** Motion-safe wrappers: collapse to an instant change when the user prefers reduced motion. */
export function rise(node: Element, params: FlyParams = {}) {
  return fly(node, {
    y: 12,
    duration: 420,
    easing: cubicOut,
    ...params,
    ...(reducedMotion() ? { duration: 0, delay: 0 } : {}),
  });
}

export function pop(node: Element, params: ScaleParams = {}) {
  return scale(node, {
    start: 0.94,
    duration: 260,
    easing: cubicOut,
    ...params,
    ...(reducedMotion() ? { duration: 0, delay: 0 } : {}),
  });
}

export function soft(node: Element, params: FadeParams = {}) {
  return fade(node, { duration: 200, ...params, ...(reducedMotion() ? { duration: 0 } : {}) });
}

/** Stagger delay capped so long lists don't take forever. */
export const stagger = (i: number, step = 35, max = 12) => Math.min(i, max) * step;

/**
 * Svelte action: adds `is-visible` once the element scrolls into view, so CSS
 * can animate it in. Elements are visible immediately under reduced motion.
 */
export function reveal(node: HTMLElement, delay = 0) {
  node.classList.add('reveal');
  node.style.setProperty('--reveal-delay', `${delay}ms`);
  if (reducedMotion() || typeof IntersectionObserver === 'undefined') {
    node.classList.add('is-visible');
    return {};
  }
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          node.classList.add('is-visible');
          observer.disconnect();
        }
      }
    },
    { rootMargin: '0px 0px -8% 0px', threshold: 0.12 },
  );
  observer.observe(node);
  return { destroy: () => observer.disconnect() };
}
