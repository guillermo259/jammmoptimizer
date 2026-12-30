// Movimiento de la landing. Un solo reloj: el ticker de GSAP mueve Lenis, y ScrollTrigger lee a Lenis.
// Todo se omite con prefers-reduced-motion: el contenido ya es visible en el HTML y el CSS.
import Lenis from 'lenis';
import { gsap } from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';

gsap.registerPlugin(ScrollTrigger);

const reduced = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const clamp = (v: number, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const root = document.documentElement;

export function initMotion() {
  setupCopy();
  if (reduced()) {
    root.classList.add('is-ready');
    return;
  }
  const lenis = setupScroll();
  setupIntro();
  setupReveals();
  setupBar(lenis);
  setupOffscreen();
  setupWeigh();
}

/* Scroll suave sobre el ticker de GSAP. En táctil, Lenis deja el scroll nativo. */
function setupScroll() {
  const lenis = new Lenis({ lerp: 0.1, anchors: { offset: -60 } });
  lenis.on('scroll', ScrollTrigger.update);
  gsap.ticker.add((time) => lenis.raf(time * 1000));
  gsap.ticker.lagSmoothing(0);
  return lenis;
}

/* Entrada del hero: espera a las fuentes (máx. 700 ms) para no animar con la tipografía de reserva. */
function setupIntro() {
  const go = () => requestAnimationFrame(() => root.classList.add('is-ready'));
  Promise.race([document.fonts.ready, new Promise((r) => setTimeout(r, 700))]).then(go);
}

/* Revelado al entrar en pantalla. Una sola vez por elemento. */
function setupReveals() {
  const items = document.querySelectorAll<HTMLElement>('[data-reveal]');
  const hero = document.querySelector('[data-hero]');
  const io = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (!e.isIntersecting) continue;
        e.target.classList.add('is-in');
        io.unobserve(e.target);
      }
    },
    { rootMargin: '0px 0px -8% 0px', threshold: 0.05 },
  );
  items.forEach((el) => {
    // Los del hero entran junto con el titular.
    if (hero?.contains(el)) {
      Promise.race([document.fonts.ready, new Promise((r) => setTimeout(r, 700))]).then(() => el.classList.add('is-in'));
    } else io.observe(el);
  });
}

/* La barra se oculta al bajar y vuelve al subir. */
function setupBar(lenis: Lenis) {
  const bar = document.querySelector<HTMLElement>('[data-bar]');
  if (!bar) return;
  let last = 0;
  lenis.on('scroll', ({ scroll }: { scroll: number }) => {
    const dy = scroll - last;
    if (Math.abs(dy) < 6) return;
    bar.classList.toggle('is-hidden', dy > 0 && scroll > 160);
    last = scroll;
  });
  // Con el foco dentro de la barra, nunca se esconde.
  bar.addEventListener('focusin', () => bar.classList.remove('is-hidden'));
}

/* Pausa las animaciones en reposo cuando el hero sale de pantalla. */
function setupOffscreen() {
  const hero = document.querySelector<HTMLElement>('[data-hero]');
  if (!hero) return;
  new IntersectionObserver(([e]) => {
    hero.toggleAttribute('data-offscreen', !e.isIntersecting);
  }).observe(hero);
}

/* Momento firma: el progreso de scroll de la sección mueve barra, cifras y porcentaje.
   Un solo driver (render) para que todo coincida en cada frame. */
function setupWeigh() {
  const section = document.querySelector<HTMLElement>('[data-weigh]');
  if (!section) return;
  const barRes = section.querySelector<HTMLElement>('[data-bar-res]')!;
  const elRes = section.querySelector<HTMLElement>('[data-res]')!;
  const elPct = section.querySelector<HTMLElement>('[data-pct]')!;
  const elSaved = section.querySelector<HTMLElement>('[data-saved]')!;
  const done = section.querySelector<HTMLElement>('[data-done]')!;

  const orig = Number(section.dataset.original);
  const res = Number(section.dataset.result);
  const locale = section.dataset.lang === 'es' ? 'es-ES' : 'en-US';
  const kb = new Intl.NumberFormat(locale, { useGrouping: 'always' as unknown as boolean });
  const one = new Intl.NumberFormat(locale, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const finalPct = (1 - res / orig) * 100;
  const ratio = res / orig;

  let lastKb = -1;
  const render = (t: number) => {
    const scale = 1 - t * (1 - ratio);
    barRes.style.transform = `scaleX(${scale})`;
    const nowKb = Math.round(orig - t * (orig - res));
    if (nowKb !== lastKb) {
      lastKb = nowKb;
      elRes.textContent = kb.format(nowKb);
      elPct.textContent = one.format(t * finalPct);
      elSaved.textContent = kb.format(orig - nowKb);
    }
    done.classList.toggle('is-done', t >= 1);
  };

  // Estado inicial de la escena: la barra del resultado parte igual al original.
  render(0);

  ScrollTrigger.create({
    trigger: section,
    start: 'top top',
    end: 'bottom bottom',
    invalidateOnRefresh: true,
    onUpdate: (self) => {
      // 12 % de pausa al inicio para leer, 18 % al final para que el 65,8 % se asiente.
      render(clamp((self.progress - 0.12) / 0.7));
    },
  });
}

/* Copiar comandos. Sin JS, el texto sigue siendo seleccionable. */
function setupCopy() {
  const live = document.querySelector<HTMLElement>('[data-live]');
  document.querySelectorAll<HTMLButtonElement>('[data-copy]').forEach((btn) => {
    let timer: number | undefined;
    btn.addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(btn.dataset.copy ?? '');
      } catch {
        return;
      }
      const label = btn.querySelector<HTMLElement>('[data-copy-text]');
      if (label) label.textContent = btn.dataset.copied ?? '';
      btn.classList.add('is-copied');
      if (live) live.textContent = btn.dataset.copied ?? '';
      clearTimeout(timer);
      timer = window.setTimeout(() => {
        if (label) label.textContent = btn.dataset.label ?? '';
        btn.classList.remove('is-copied');
        if (live) live.textContent = '';
      }, 1800);
    });
  });
}
