'use strict';

// One frame loop for the page. It rests when nobody has asked for a frame.
const frames = new Map();
let frameId = 0, looping;
function nextFrame(work) {
  frames.set(++frameId, work);
  looping ||= requestAnimationFrame(now => {
    looping = null;
    const due = [...frames];
    for (const [id, work] of due) {
      if (!frames.delete(id)) continue;
      try { work(now); } catch (error) { reportError(error); }
    }
  });
  return frameId;
}
function cancelFrame(id) { frames.delete(id); }

// The flock's yard. One unit is 1/900 of a full-height desktop stage, and
// every place below is in units, so the whole day scales as one drawing.
const sceneryArt = farmModel();
const walk = (() => {
  const root = document.documentElement;
  const section = document.querySelector('#flock');
  const route = document.querySelector('.route');
  const marker = route.querySelector('.distance');
  const rail = route.querySelector('.rail');
  const panels = [...rail.children];
  const hen = document.querySelector('#chase');
  const controls = document.querySelector('.utilities');
  const flockIndex = panels.indexOf(section);
  const onFarm = () => form === 'held';
  const end = () => W * (panels.length - 1) + travel;
  const stopAt = i => W * i + (i > flockIndex ? travel : 0);
  const stripBox = () => (onFarm() ? marker : section).getBoundingClientRect();
  function pan() {
    if (!onFarm()) return;
    const x = clamp(0, scrollY, end()) - clamp(0, scrollY - flockIndex*W, travel);
    sceneryArt.pan(clamp(0,scrollY,end()));
    rail.style.transform = `translate3d(${-x}px,0,0)`;
    if (hen.parentNode !== rail) rail.append(hen);
    hen.style.setProperty('--pan', x + 'px');
    controls.classList.toggle('along', x >= W*.38);
    controls.style.transform = x >= W*.38 ? `translateX(${x}px)` : '';
  }
  function visit(y) {
    lenis?.reset();
    scrollTo({ top: y, behavior: 'instant' });
    pan();
  }
  const [stage, scroller, track] = ['.view', '.walk', '.track'].map(s => section.querySelector(s));
  const labels = [...section.querySelectorAll('label')];
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  const touch = matchMedia('(pointer: coarse)');
  const clamp = (low, x, high) => Math.max(low, Math.min(high, x));

  const LENGTH = 4800, COOP = 4310;
  // Centre of each bird and how far its feet are from the bottom.
  const SPOTS = [
    [200, 206], [450, 222], [665, 192],
    [1320, 200], [1575, 220], [1790, 192],
    [2330, 206], [2745, 220], [2945, 190],
    [3440, 200], [3690, 218], [3895, 190],
  ];

  let form, W, H, u, shift, travel = 0, progress = 0, mark, lenis;
  let moving = [];
  const relaid = [], approached = [];
  // A frame as tall as its page never scrolls, however long the page gets.
  // Inside a frame, wait for proof that scrolling happens in here.
  const framed = window !== window.top;
  let scrolls = !framed;

  function scenery() {
    const grass = (...at) => at.map(([x, y]) => `M${x} ${y}l-13-24 19 17 5-31 7 30 17-15-10 23z`).join('');
    const cloud = (x, y, s) => `<path transform="translate(${x} ${y})scale(${s})" d="M0 70a35 35 0 0 1 32-39 52 52 0 0 1 96-10 40 40 0 0 1 58 22 26 26 0 0 1 30 27z"/>`;
    const dots = [[90, 90, 4], [210, 230, 3], [330, 60, 3], [420, 170, 5], [600, 110, 3], [640, 262, 3], [840, 50, 4], [1010, 150, 3], [1200, 170, 4], [1290, 80, 3]];
    const sky = document.createElement('div');
    sky.className = 'sky';
    sky.setAttribute('aria-hidden', 'true');
    sky.innerHTML = `
      <svg class="clouds" viewBox="0 0 3000 400"><g>${cloud(930, 20, .66)}${cloud(1390, 176, 1)}${cloud(1850, 84, 1.1)}${cloud(2400, 110, .8)}</g></svg>
      <div class="dusk"><svg viewBox="0 0 300 900" preserveAspectRatio="none"><path d="M300 0H190C120 40 130 110 170 140 70 150 50 260 130 300 20 320 0 440 90 490 10 530 20 660 110 690 60 740 70 850 120 900H300z"/></svg></div>
      <div class="dark"><svg viewBox="0 0 300 900" preserveAspectRatio="none"><path d="M300 0H250C90 220 0 480 0 900H300z"/></svg>
        <svg class="stars" viewBox="0 0 1400 300">${dots.map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}"/>`).join('')}</svg></div>
      <svg class="sun" viewBox="0 0 2 2"><circle cx="1" cy="1" r="1"/></svg>
      <svg class="hills" viewBox="0 0 4400 340" preserveAspectRatio="none">
        <path class="early"/>
        <path class="late" d="M0 340C140 190 280 90 470 80 680 70 780 150 900 170 1040 70 1260 40 1440 140 1620 90 1820 60 2000 150 2220 60 2520 60 3020 170V340z"/>
      </svg>`;
    stage.prepend(sky);
    const ground = document.createElement('div');
    ground.innerHTML = `<svg class="ground" aria-hidden="true">
      <path class="one" d="M-9999 392H0C300 370 700 372 1400 396V800H-9999z"/>
      <path class="blades" d="${grass([800, 486], [935, 446], [850, 704])}"/>
      <g class="grain"><circle cx="312" cy="642" r="5"/><circle cx="334" cy="655" r="5"/><circle cx="350" cy="637" r="5"/><circle cx="322" cy="669" r="5"/></g>
      <path class="two" d="M955 800C1000 640 1050 384 1260 380 1600 368 1900 384 2400 392V800z"/>
      <path class="three" d="M2000 800C2050 640 2100 380 2310 378 2700 366 3000 380 3500 392V800z"/>
      <path class="four" d="M3050 800C3100 640 3150 386 3370 380 3800 368 4300 378 9999 380V800z"/>
      <path fill="#f5d698" d="M-9999 522H9999V670H-9999Z"/>
    </svg>`;
    track.prepend(ground.firstChild);
    sceneryArt.walk(track.querySelector('.ground'));
    labels.forEach((label, i) => {
      label.style.setProperty('--x', SPOTS[i][0]);
      label.style.setProperty('--y', SPOTS[i][1]);
      const pose = document.createElement('div');
      pose.className = 'pose';
      pose.setAttribute('aria-hidden', 'true');
      label.append(pose);
    });
  }

  // The heading's words, measured from the left end of the yard. Nothing
  // that moves behind them may touch them.
  function introduction() {
    const from = track.getBoundingClientRect();
    const boxes = [...section.querySelectorAll('.heading > *')].map(element => {
      const range = document.createRange();
      range.selectNodeContents(element);
      return range.getBoundingClientRect();
    });
    return {
      right: Math.max(...boxes.map(r => r.right)) - from.left,
      bottom: Math.max(...boxes.map(r => r.bottom)) - from.top,
    };
  }
  // Clouds start to the right of the words, and the hills stay under them.
  // On a wide window the near hills go on until the late ones take over.
  function clearSky() {
    const words = introduction();
    stage.querySelector('.clouds g').setAttribute('transform', `translate(${Math.max(0, words.right / u + 40 - 930)})`);
    const late = (form === 'held' ? .92 : .66) * W / u;
    stage.querySelector('.late').setAttribute('transform', `translate(${late})`);
    let hills = 'M0 190C160 70 330 60 480 150', x = 0;
    do {
      hills += ` ${x + 640} 40 ${x + 860} 10 ${x + 1040} 130 ${x + 1180} 80 ${x + 1330} 90 ${x + 1450} 170 ${x + 1580} 90 ${x + 1760} 70 ${x + 1900} 150`;
      x += 1420;
    } while (x + 480 < late + 330);
    stage.querySelector('.early').setAttribute('d', hills + ` ${x + 600} 200 ${x + 670} 280 ${x + 740} 340H0z`);
    const peak = words.right / u < 480 ? 90 : 54;
    const room = (H - 340 * u - words.bottom - 8) / ((340 - peak) * u);
    const hillsHeight = 340 * u * clamp(.15, room, 1);
    stage.querySelector('.hills').style.height = hillsHeight + 'px';
  }

  // Everything that moves is a function of one number between 0 and 1.
  // The browser can run these from the scroll position by itself. Where it
  // can't, the scroll listener sets the same animations by hand.
  function choreograph() {
    for (const animation of moving) animation.cancel();
    moving = [];
    if (!form) return;
    const held = form === 'held';
    const Clock = held ? window.ViewTimeline : window.ScrollTimeline;
    const timeline = Clock && (held
      ? new Clock({ subject: marker, axis: 'block' })
      : new Clock({ source: scroller, axis: 'inline' }));
    const range = held ? { rangeStart: 'contain 0%', rangeEnd: 'contain 100%' } : {};
    const add = (element, places) => {
      const animation = element.animate(
        places.map(([offset, x, y = 0]) => ({ offset, transform: `translate(${x.toFixed(2)}px,${y.toFixed(2)}px)` })),
        timeline ? { fill: 'both', timeline, ...range } : { fill: 'both', duration: 1000 });
      if (!timeline) animation.pause();
      moving.push(animation);
    };
    const part = name => stage.querySelector(name);
    const across = 300 * u;
    if (held) add(track, [[0, 0], [1, -travel]]);
    if (!held) {
      add(part('.hills'), [[0, 0], [1, -.35 * travel]]);
      add(part('.clouds'), [[0, 0], [1, -.15 * travel]]);
      add(part('.dusk'), [[0, W], [.4, W], [.86, -across], [1, -across]]);
      add(part('.dark'), [[0, W], [.72, W], [1, -across]]);
    }
    // Up from behind the hills on the left, over, and down behind the coop.
    const start = (held ? .57 : .12) * W, end = (COOP - shift) * u - travel;
    const rise = held ? H * .19 : H - 505*u, set = held ? H * .23 : H - 480*u, high = 115*u;
    // It stays below the introduction until that has gone past on the left.
    const words = introduction(), low = words.bottom + 8 + 65 * u;
    const clear = clamp(0, (words.right + 8 + 65 * u - start) / (travel + end - start), 1);
    add(part('.sun'), [...Array.from({ length: 33 }, (_, i) => i / 32), clear].sort((a, b) => a - b).map(t => {
      const y = rise + (set - rise) * t - ((rise + set) / 2 - high) * Math.sin(Math.PI * t);
      const avoid = start > words.right + 65*u ? 0 : low - Math.max(0, t - clear) * 5 * H;
      return [t, start + (end - start) * t, Math.max(y,avoid)];
    }));
    moving.timed = !timeline;
    seek();
  }

  function seek() {
    if (moving.timed) for (const animation of moving) animation.currentTime = progress * 1000;
    // Live pictures cost a little on every frame, seen or not. Birds well
    // out of view, or whose feet have left at the top, go back to stills.
    const { top, bottom } = stripBox();
    const close = !!form && top < 1.5 * innerHeight && bottom > 150 * u;
    let changed = false;
    labels.forEach((label, i) => {
      const x = (SPOTS[i][0] - shift) * u - travel * progress;
      const near = close && x > -.5 * W && x < 1.5 * W;
      changed ||= near !== label.classList.contains('near');
      label.classList.toggle('near', near);
    });
    if (changed) for (const work of approached) work();
  }

  function choose() {
    if (reduced.matches || !CSS.supports('height', '1svh')) return '';
    if (framed && scrolls) scrolls = root.scrollHeight > innerHeight + 1;
    return scrolls && (innerHeight >= 470 || (innerHeight >= 340 && innerWidth >= 560)) ? 'held' : 'strip';
  }

  function layout() {
    const next = choose();
    const width = root.clientWidth;
    if (next === form && width === W && stage.clientHeight === H && onFarm()) return;
    const place = mark;
    form = next;
    section.classList.toggle('yarded', !!form);
    section.classList.toggle('held', form === 'held');
    root.classList.toggle('journey', onFarm());
    route.style.height = marker.style.height = marker.style.top = rail.style.transform = '';
    if (!onFarm() && hen.parentNode === rail) {
      controls.classList.remove('along');
      controls.style.transform = '';
      document.body.append(hen);
      hen.style.removeProperty('--pan');
    }
    W = width;
    H = stage.clientHeight;
    if (form) {
      u = form === 'held' ? Math.min(H, Math.max(W,H*.78)) / 900 : H / 800;
      // Start the yard on the page's own left margin.
      shift = 100 - parseFloat(getComputedStyle(section.querySelector('.heading')).paddingLeft) / u;
      // Stop with the coop well in view. On a very wide window more night
      // follows it, so that the last view is all one ground and runs into
      // the scene below.
      const units = Math.max(Math.min(LENGTH, COOP + Math.max(361,W / u / 2)), W / u + 3260) - shift;
      travel = units * u - W;
      section.style.setProperty('--u', u + 'px');
      section.style.setProperty('--shift', shift);
      track.style.width = units * u + 'px';
      const ground = track.querySelector('.ground');
      ground.setAttribute('viewBox', `${shift} 0 ${units} 800`);
      // The held yard moves by transform, which the browser can't scroll to
      // show a match for Find. So it also stands in the middle of a box that
      // can scroll. That box never stays moved: see found().
      track.style.marginLeft = form === 'held' ? travel + 'px' : '';
      if (onFarm()) {
        const lane = sceneryArt.landscape(W,H,travel,u,shift);
        labels.forEach((label,i) => {
          const [x,y] = SPOTS[i];
          label.style.setProperty('--y',lane(x)+y-205);
        });
        route.style.height = H + end() + 'px';
        marker.style.top = stopAt(flockIndex) + 'px';
        marker.style.height = H + travel + 'px';
        pan();
      } else {
        labels.forEach((label,i) => label.style.setProperty('--y',SPOTS[i][1]));
      }
      rewind();
      clearSky();
    } else {
      travel = 0;
      track.style.width = track.style.marginLeft = '';
    }
    if (!onFarm()) sceneryArt.vertical();
    glide();
    choreograph();
    if (place) restore(place);
    lenis?.resize();
    if (place?.inside) reveal(document.activeElement);
    for (const work of relaid) work();
  }

  // The visitor's place is a section and how far into it they are. Within
  // the yard that is the same step of the walk, whichever form it takes.
  function remember() {
    const { top } = stripBox();
    if (form === 'held') progress = clamp(0, -top / travel, 1);
    if (form === 'strip') progress = clamp(0, scroller.scrollLeft / travel, 1);
    // A strip can be in full view well below the top of a tall window.
    // The last stop can land a fraction of a pixel past its CSS position.
    // Keep the coops as the resize anchor when a phone rotates there.
    if (onFarm() && scrollY <= end() + 1) {
      const inside = scrollY >= W*flockIndex && scrollY <= W*flockIndex+travel;
      const stageX = clamp(0,(scrollY - progress * travel) / W,panels.length - 1);
      const i = Math.floor(stageX);
      mark = { element: panels[i], part: stageX - i, inside, progress, form };
      return;
    }
    const strip = section.getBoundingClientRect();
    const seen = Math.min(strip.bottom, innerHeight) - Math.max(strip.top, 0);
    if (form === 'strip' && seen > .6 * strip.height) {
      mark = { element: section, progress, part: -strip.top / strip.height, inside: true, form };
      return;
    }
    const below = document.querySelectorAll('#install,#questions,footer');
    for (const element of (onFarm() ? below : [...panels, ...below])) {
      const r = element.getBoundingClientRect();
      if (r.bottom > 1) {
        mark = { element, progress, part: -r.top / r.height, inside: element === section && r.bottom >= innerHeight - 1, form };
        return;
      }
    }
  }
  function restore({ element, part, progress: step, inside, form: before }) {
    const r = element.getBoundingClientRect();
    let y = r.top + scrollY + part * r.height;
    progress = step;
    if (form === 'strip') scroller.scrollLeft = step * travel;
    const index = panels.indexOf(element);
    if (onFarm() && index >= 0) y = W * (index + part) + (index >= flockIndex ? step * travel : 0);
    if (inside && onFarm()) y = stopAt(flockIndex) + step * travel;
    if (inside && form === 'strip' && before === 'held') y = r.top + scrollY;
    visit(y);
    seek();
  }

  // Lenis eases the wheel on pages that scroll themselves. The walk has no
  // easing of its own: it only ever reads the page's scroll position.
  let gliding = false, broken = false, expected, settled;
  function glide() {
    const wanted = form === 'held' && !touch.matches && !framed && !broken && window.Lenis;
    if (!wanted) {
      lenis?.destroy();
      lenis = null;
    } else if (!lenis) {
      try {
        lenis = new Lenis({ lerp: .14, anchors: false, gestureOrientation: 'both', virtualScroll: sideways });
      } catch (error) { giveUp(error); }
    }
  }
  // Without Lenis the page scrolls as the browser does it.
  function giveUp(error) {
    broken = true;
    gliding = false;
    const failed = lenis;
    lenis = null;
    reportError(error);
    try { failed?.destroy(); } catch { /* reported above */ }
  }
  function sideways(data) {
    const { deltaX, deltaY, event } = data;
    if (event.type !== 'wheel' || Math.abs(deltaX) <= Math.abs(deltaY)) return true;
    const step = nudge(lenis.targetScroll, deltaX, event.target);
    data.deltaX = step;
    data.deltaY = 0;
    return step !== 0;
  }
  // Keep the credits reachable on a horizontal trackpad, too.
  function nudge(from, delta, target) {
    if (!route.contains(target) && from < end() - 1) return 0;
    return clamp(0, from + delta, root.scrollHeight - innerHeight) - from;
  }
  function advance(now) {
    if (!lenis) return gliding = false;
    // A key, focus, find-in-page or the scroll bar has moved the page since
    // the last frame. That always wins over the rest of a glide.
    try {
      if (Math.abs(scrollY - expected) > 2) lenis.reset();
      if (!lenis.isAnimating) return gliding = false;
      lenis.raf(now);
    } catch (error) { return giveUp(error); }
    expected = scrollY;
    nextFrame(advance);
  }
  function wake(from) {
    // Lenis may not have heard this event yet, so the first frame decides.
    if (gliding || !lenis) return;
    gliding = true;
    expected = from;
    nextFrame(now => {
      if (lenis) lenis.time = now - 1000 / 60;
      advance(now);
    });
  }
  addEventListener('wheel', event => {
    aim = null;
    if (lenis) return wake(scrollY);
    if (form === 'held' && !event.ctrlKey && Math.abs(event.deltaX) > Math.abs(event.deltaY)) {
      scrollBy(0, nudge(scrollY, event.deltaX * (event.deltaMode ? 17 : 1), event.target));
    }
  }, { passive: true });
  addEventListener('keydown', ({ key }) => {
    if (gliding && /^(Arrow|Page|Home|End|Tab| )/.test(key)) lenis.reset();
  }, true);
  // A press takes hold of the page, so what is under it is what gets picked.
  addEventListener('pointerdown', () => { if (gliding) lenis.reset(); }, true);
  let finger;
  route.addEventListener('pointerdown', event => { finger = event.pointerType === 'touch' && !event.target.closest('.shirt') ? event.clientX : null; });
  route.addEventListener('pointermove', event => {
    if (event.pointerType !== 'touch' || finger == null || form !== 'held') return;
    scrollBy(0, nudge(scrollY, finger - event.clientX, stage));
    finger = event.clientX;
  });

  // Bring a bird chosen by keyboard, with the rest of its group if there is
  // room, to the middle of the view.
  function reveal(target) {
    if (!form || !section.contains(target) || !target.matches('input:focus-visible')) return;
    const middle = element => {
      const r = element.getBoundingClientRect();
      return [r.left + r.width / 2 - track.getBoundingClientRect().left, r.width];
    };
    const birds = [...target.closest('.lineup').children].map(middle);
    const [first, last] = [birds[0], birds.at(-1)];
    const wide = last[0] + last[1] / 2 - first[0] + first[1] / 2;
    const centre = wide < W * .94 ? (first[0] + last[0]) / 2 : middle(target.parentElement)[0];
    const step = clamp(0, centre - W / 2, travel);
    if (form === 'strip') return scroller.scrollTo({ left: step, behavior: 'instant' });
    rewind();
    walkTo(step);
  }
  section.addEventListener('focusin', ({ target }) => reveal(target));

  let rest;
  function rewind() {
    if (form !== 'held') return;
    scroller.scrollTop = 0;
    scroller.scrollLeft = travel;
    rest = scroller.scrollLeft;
  }
  // The browser has scrolled the box to show something in it, such as a
  // match for Find. Walk the page there instead.
  let aim;
  function found() {
    if (form !== 'held' || aim != null) return;
    const off = scroller.scrollLeft - rest;
    if (Math.abs(off) < 1 && !scroller.scrollTop) return;
    // The browser aimed at the yard as it was last drawn. It may aim again
    // for a frame, or until the page has loaded, so settle it after that.
    aim = -track.getBoundingClientRect().left;
    rewind();
    if (Math.abs(off) < 1) return aim = null;
    walkTo(aim);
    const settle = () => nextFrame(() => nextFrame(() => {
      rewind();
      if (aim != null) walkTo(aim);
      aim = null;
    }));
    if (document.readyState === 'complete') settle();
    else addEventListener('load', settle, { once: true });
  }
  function walkTo(step) {
    visit(stopAt(flockIndex) + clamp(0, step, travel));
  }
  // Some searches only select their match. Nobody can select words that are
  // out of view by hand, so go there.
  document.addEventListener('selectionchange', () => {
    const range = form && document.getSelection().rangeCount && document.getSelection().getRangeAt(0);
    if (!range || range.collapsed || range.startContainer !== range.endContainer || !track.contains(range.startContainer)) return;
    const { left, right } = range.getBoundingClientRect();
    if (left >= 0 && right <= W) return;
    const step = (left + right - W) / 2 - track.getBoundingClientRect().left;
    if (form === 'strip') scroller.scrollTo({ left: step, behavior: 'instant' });
    else walkTo(step);
  });

  // A page that is loaded again gets its strip back where it was. The
  // browser only remembers how far down the page itself was.
  function keep() {
    if (form !== 'strip') return;
    try { history.replaceState({ ...history.state, yard: progress }, ''); } catch { /* some frames forbid it */ }
  }
  function recall() {
    const place = history.state?.yard;
    if (form === 'strip' && place >= 0) scroller.scrollLeft = place * travel;
  }

  function goTo(el) {
    const i = panels.findIndex(panel => panel.contains(el));
    if (i < 0 || !onFarm()) return;
    visit(stopAt(i));
  }
  route.addEventListener('focusin', e => {
    if (controls.classList.contains('along') && controls.contains(e.target)) return;
    if (e.target.matches(':focus-visible') && !section.contains(e.target)) goTo(e.target);
  });
  document.addEventListener('click', e => {
    const a = e.target.closest('a[href^="#"]');
    if (!a || ['#questions','#install'].includes(a.hash) || !onFarm() || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
    e.preventDefault();
    const target = a.hash === '#home' ? panels[0] : document.querySelector(a.hash);
    if (location.hash !== a.hash) {
      try { history.pushState(null, '', a.hash); } catch { /* standalone sandbox */ }
    }
    goTo(target);
    target.tabIndex = -1;
    target.focus({ preventScroll: true });
  });
  addEventListener('keydown', e => {
    if (!onFarm() || e.defaultPrevented || e.altKey || e.metaKey || e.ctrlKey || e.target.matches('input')) return;
    if (!['ArrowRight','ArrowLeft'].includes(e.key)) return;
    e.preventDefault();
    visit(clamp(0,scrollY + (e.key === 'ArrowRight' ? 1 : -1)*W*.25,root.scrollHeight - innerHeight));
  });
  function fragment() {
    if (!onFarm()) return;
    const id = location.hash.slice(1);
    const target = id === 'home' ? panels[0] : document.getElementById(id);
    if (target) goTo(target);
  }
  addEventListener('hashchange', fragment);
  scenery();
  layout();
  if (location.hash && performance.getEntriesByType('navigation')[0]?.type === 'navigate') nextFrame(fragment);
  recall();
  remember();
  addEventListener('popstate', recall);
  addEventListener('scroll', event => {
    if (event.target !== document && event.target !== scroller) return;
    if (event.target === scroller && form !== 'strip') {
      if (form) found();
      return;
    }
    pan();
    remember();
    seek();
    // A finger is moving the birds under the page's own: let her step aside.
    if (event.target === scroller) {
      root.classList.add('swiping');
      clearTimeout(settled);
      settled = setTimeout(() => {
        root.classList.remove('swiping');
        keep();
      }, 180);
    }
    if (framed && !scrolls && scrollY > 0) {
      scrolls = true;
      layout();
    }
  }, { passive: true, capture: true });
  addEventListener('resize', layout);
  // The heading takes another width once its own font is in.
  document.fonts.ready.then(() => {
    if (!form) return;
    clearSky();
    choreograph();
  });
  reduced.addEventListener('change', layout);
  touch.addEventListener('change', layout);
  return { labels, onlayout(work) { relaid.push(work); }, onapproach(work) { approached.push(work); }, get form() { return form; }, get unit() { return u; } };
})();

// Each bird in the yard does one thing when it comes into view, played by
// the core in a single simulation that they take turns using.
function yardActs(core, running) {
  const slot = core.launch(0);
  const SCENE = 200, TILT = .544639;
  const acts = {
    peck: { from: .2, lasts: 1.74 },
    look: { from: 7.07, lasts: 2.4 },
    scratch: { from: .2, lasts: 1.2, scroll: [.12, .52] },
    crow: { from: 20.9, lasts: 1.4, wake: .5 },
  };
  const parts = ['peck', 'crow', 'look', 'look', 'scratch', 'peck', 'peck', 'look', 'look', 'scratch', 'look', 'peck'];
  const birds = walk.labels.map((label, i) => ({
    id: i, act: acts[parts[i]], layer: label.querySelector('.pose'), label,
    height: label.dataset.body === 'rooster' ? 107.5 : label.dataset.body === 'chick' ? 46 : 84,
    heading: label.dataset.body === 'rooster' ? 2.7 : .4,
  }));
  for (const bird of birds) bird.paint = pictures(core, slot, bird.layer, SCENE);
  let current, elapsed, last, frame, timer, point, density;
  const safePlay = guarded(play);

  function step(dt, x, y, scroll = 0, detail = .05) {
    core.step(slot, dt, x, y, 0, 0, scroll, SCENE, SCENE, detail);
    while (core.take_cue(slot) !== -1n) { /* the yard is silent */ }
  }
  // Put the bird on its spot, facing the way its still picture does, and let
  // it settle into the pose that its act starts from.
  function pose(bird) {
    core.restart(slot);
    core.choose(slot, bird.id, true);
    const gap = .62 * bird.height;
    step(0, SCENE / 2 + gap, SCENE * .75);
    const angle = Math.atan2(Math.sin(bird.heading) * TILT, Math.cos(bird.heading));
    const reach = gap / Math.hypot(Math.cos(angle), Math.sin(angle) / TILT);
    point = [SCENE / 2 + reach * Math.cos(angle), SCENE * .75 + reach * Math.sin(angle)];
    for (let i = 0; i < 20; i++) step(1 / 60, ...point);
    for (let t = bird.act.from; t > 0; t -= .1) step(Math.min(t, .1), ...point);
    density = 150 * walk.unit / 84 * Math.min(2, devicePixelRatio);
    step(0, ...point, 0, density);
    bird.paint(false);
    bird.posed = true;
    bird.label.classList.add('posed');
  }
  function play(now) {
    frame = null;
    if (!running() || !walk.form) return stop();
    const dt = Math.min(.05, (now - (last ?? now)) / 1000);
    last = now;
    const { act } = current;
    const before = elapsed;
    elapsed += dt;
    const hit = t => before < t && elapsed >= t;
    const scroll = act.scroll?.some(hit) ? -1 : 0;
    const [x, y] = point;
    step(dt, act.wake && hit(act.wake) ? x + 8 : x, y, scroll, density);
    current.paint(false);
    if (elapsed < act.lasts) return frame = nextFrame(safePlay);
    current.done = true;
    current = null;
    next(240);
  }
  function still(bird) {
    bird.done = true;
    bird.label.classList.remove('posed');
  }
  function stop() {
    cancelFrame(frame);
    if (current) current.posed = false;
    current = frame = null;
  }
  function next(wait = 60) {
    clearTimeout(timer);
    timer = setTimeout(() => {
      if (current || !running() || !walk.form) return;
      current = birds.find(bird => bird.seen && !bird.done);
      if (current) {
        pose(current);
        elapsed = 0;
        last = null;
        frame = nextFrame(safePlay);
        return;
      }
      // Get the ones close by ready. Rusty should be asleep when he appears.
      const coming = birds.find(bird => !bird.posed && !bird.done && bird.label.classList.contains('near'));
      if (coming) {
        pose(coming);
        next();
      }
    }, wait);
  }
  const watch = new IntersectionObserver(entries => {
    for (const { target, isIntersecting, intersectionRatio } of entries) {
      const bird = birds[walk.labels.indexOf(target)];
      bird.seen = intersectionRatio >= .95;
      // Out of sight in the middle of it. That was her one time.
      if (!isIntersecting && bird === current) {
        still(bird);
        stop();
      }
    }
    next();
  }, { threshold: [0, .95] });
  for (const { label } of birds) watch.observe(label);
  walk.onlayout(() => {
    stop();
    for (const bird of birds) {
      if (bird.done) still(bird);
      bird.posed = false;
    }
    next();
  });
  walk.onapproach(() => next());
  next();
  return () => {
    if (running()) next();
    else stop();
  };
}
