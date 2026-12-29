const clips = document.currentScript.dataset.clips?.split(' ') ?? JSON.parse(document.querySelector('#sounds').textContent);
const root = document.documentElement;
const perch = document.querySelector('.perch img');
const yard = document.querySelector('#chase');
const pause = document.querySelector('#pause');
const sound = document.querySelector('#sound');
const picker = document.querySelector('fieldset');
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const touch = matchMedia('(pointer: coarse)');
let failed = false;

function fallback() {
  failed = true;
  root.classList.add('still');
  root.classList.remove('ready', 'playing', 'demo');
  yard.hidden = picker.disabled = true;
  document.querySelectorAll('.started').forEach(el => el.classList.remove('started'));
  document.querySelectorAll('label').forEach(el => el.classList.remove('posed'));
  document.querySelectorAll('label img').forEach(el => el.style.visibility = '');
  document.querySelectorAll('canvas').forEach(el => el.remove());
}
function guarded(drawFrame) {
  return now => {
    if (failed) return;
    try { drawFrame(now); } catch (error) {
      reportError(error);
      fallback();
    }
  };
}

async function load() {
  if (!window.WebAssembly || !window.DecompressionStream || !CSS.supports('height', '1svh')) return fallback();
  const inline = document.querySelector('#wasm');
  const source = inline
    ? new Blob([Uint8Array.from(atob(inline.textContent), c => c.charCodeAt(0))]).stream()
    : (await fetch('chase.bin')).body;
  const bytes = await new Response(source.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
  // Unsupported Wasm features (including SIMD) leave the static page intact.
  if (!WebAssembly.validate(bytes)) return fallback();
  const { instance } = await WebAssembly.instantiate(bytes);
  start(instance.exports);
}

// Reuse the destination between frames of a given tile. Most pixels are
// either opaque or empty, so only the edges need a divide per channel.
const imageCache = new WeakMap();
// The core stores premultiplied channels. ImageData needs straight RGBA.
function draw(core, canvas, ptr, w, h, x = 0, y = 0) {
  const src = new Uint8Array(core.memory.buffer, ptr, w * h * 4);
  const ctx = canvas.getContext('2d');
  let image = imageCache.get(canvas);
  if (!image || image.width !== w || image.height !== h) {
    image = ctx.createImageData(w, h);
    imageCache.set(canvas, image);
  }
  const out = image.data;
  out.set(src);
  for (let j = 0; j < src.length; j += 4) {
    const alpha = src[j + 3];
    if (!alpha || alpha === 255) continue;
    out[j] = src[j] * 255 / alpha;
    out[j + 1] = src[j + 1] * 255 / alpha;
    out[j + 2] = src[j + 2] * 255 / alpha;
  }
  ctx.putImageData(image, x, y);
}

function pictures(core, slot, layer = yard, sceneWidth, patch) {
  const tiles = new Map();
  let reading = [];
  return (refresh, airborne = false) => {
    // Measure only after layout or scroll. On touch screens a stationary
    // chicken can otherwise cover the same sentence indefinitely.
    if (refresh) {
      reading = layer === yard && touch.matches ? Array.from(document.querySelectorAll(
        'header, h1, h2, h3, p, .download, .foot a, label, #watch, #try button span, #barn button span, #barn a, summary, footer'
      ), el => el.getBoundingClientRect()) : [];
    }
    let overlaps = false;
    const stale = new Set(tiles.keys());
    for (let i = 0; i < core.count(slot); i++) {
      const id = core.id(slot, i);
      const n = core.side(slot, i);
      if (!n) continue;
      stale.delete(id);
      let canvas = tiles.get(id);
      if (!canvas) {
        canvas = document.createElement('canvas');
        tiles.set(id, canvas);
        layer.append(canvas);
      }
      const resized = canvas.width !== n || canvas.height !== n;
      if (resized) canvas.width = canvas.height = n;
      if (resized || core.changed(slot, i)) draw(core, canvas, core.pixels(slot, i), n, n);
      const width = core.width(slot, i);
      const left = core.left(slot, i);
      let top = core.top(slot, i);
      if (layer === yard && !(airborne && id === core.leader(slot))) {
        // The raster's origin is 72% down the tile. Project each individual
        // footfall, even a trailing chick on the far side of a bend.
        const anchor = width*.72;
        top = sceneryArt.feet(left+width/2,top+anchor,Math.min(23,width*.11))-anchor;
      }
      if (patch) {
        const anchor = width*.72;
        top = sceneryArt.feet(left+width/2,top+anchor,13,patch)-anchor;
        layer.style.zIndex = Math.round(1000*(top+anchor)/innerHeight);
      }
      if (layer === yard || patch) {
        canvas.classList.toggle('passing', sceneryArt.passing(left+width/2,patch,top+width*.72));
      }
      overlaps ||= reading.some(r => r.left < left + width * .8 && r.right > left + width * .2
        && r.top < top + width * .82 && r.bottom > top + width * .31);
      // Scene positions are relative to the picture's own box so the stage
      // can resize without changing the simulation's coordinate system.
      canvas.style.width = sceneWidth ? width / sceneWidth * 100 + '%' : width + 'px';
      if (layer === yard) {
        canvas.classList.toggle('follower', id !== core.leader(slot));
        canvas.style.zIndex = Math.min(989, Math.round(1000*(top+width*.72)/innerHeight));
      } else canvas.style.zIndex = i;
      canvas.style.transform = sceneWidth
        ? `translate(${left / width * 100}%,${top / width * 100}%)`
        : `translate(${left}px,${top}px) scale(var(--magnify,1))`;
    }
    if (layer === yard) yard.classList.toggle('reading', overlaps);
    for (const id of stale) {
      tiles.get(id).remove();
      tiles.delete(id);
    }
  };
}

function previews(core, running) {
  const canvas = document.createElement('canvas');
  canvas.setAttribute('aria-hidden', 'true');
  const ctx = canvas.getContext('2d');
  const inView = new Set();
  let hovered, focused, current, frame, start;
  function turn(now) {
    start ??= now;
    const n = canvas.width;
    const ptr = core.portrait(+current.value, Math.max(0, now - start) / 1000, n / 2.2);
    ctx.clearRect(0, 0, n, n);
    draw(core, canvas, ptr, core.bounds(2), core.bounds(3),
      Math.round(n / 2) + core.bounds(0), Math.round(n * .8) + core.bounds(1));
    frame = nextFrame(safeTurn);
  }
  const safeTurn = guarded(turn);
  function update() {
    const next = running() && [hovered, focused].find(input => inView.has(input));
    if (current === next) return;
    cancelFrame(frame);
    canvas.remove();
    if (current) {
      current.nextElementSibling.style.visibility = '';
      current.parentNode.classList.remove('turning');
    }
    current = next;
    if (!current) return;
    const img = current.nextElementSibling;
    canvas.width = canvas.height = Math.round(img.width * Math.min(devicePixelRatio, 2));
    current.parentNode.append(canvas);
    current.parentNode.classList.add('turning');
    img.style.visibility = 'hidden';
    start = undefined;
    safeTurn(performance.now());
  }
  const watch = new IntersectionObserver(entries => {
    for (const { target, isIntersecting } of entries) {
      if (isIntersecting) inView.add(target);
      else inView.delete(target);
    }
    update();
  });
  for (const input of picker.elements) {
    watch.observe(input);
    input.onpointerenter = e => { if (e.pointerType !== 'touch') { hovered = input; update(); } };
    input.onpointerleave = () => { hovered = null; update(); };
    input.onfocus = () => { if (input.matches(':focus-visible')) { focused = input; update(); } };
    input.onblur = () => { focused = null; update(); };
  }
  return update;
}

function start(core) {
  const slot = core.launch(Date.now());
  const paint = pictures(core, slot);
  const audio = audioPlayer(() => calls.stop());
  const demo = desktopDemo();
  let paused = reduced.matches;
  const running = () => !failed && !paused && !document.hidden;
  const calls = gateCalls(core, audio, running);
  const play = cue => { if (!calls.active) audio.play(cue); };
  const updatePreview = previews(core, running);
  const updateScenes = scenes(core, play, paused, visibility);
  const updateYard = yardActs(core, running);
  const updateChicks = foragers(core, running);
  let x, y, w, h, density, size, held = 0, pressed = 0, scroll = 0;
  let choice = 0, moved = false;
  let last, timer, frame, due = 0, dirty = true, layout = true;
  let burst = 0, inYard = true;
  const jump = () => { burst = 4; wake(); };
  const blocks = looseLetters(running, jump);
  const corn = document.querySelector('#corn');
  let meal, tug, guided;
  // Start a hen's chase with two of her own hatchlings, using actual Quick
  // rest at thumbnail resolution. Wake her before handing her the pointer.
  let family = false;
  function joinFamily() {
    if (family || !moved || picker.elements[choice].parentElement.dataset.body !== 'hen') return;
    family = true;
    const start = Math.max(size,Math.min(w-size,x));
    const sample = px => {
      core.step(slot,.1,px,y,0,0,0,w,h,.02);
      while (core.take_cue(slot) !== -1n) { /* silent pre-roll */ }
    };
    for (let i=0; i<635; i++) sample(start-size*.8);
    for (let i=0; i<15; i++) sample(start);
  }
  function leaveCorn() {
    meal = null;
    corn.classList.remove('pecked');
    for (const animation of corn.getAnimations({ subtree:true })) animation.cancel();
  }
  corn.onclick = () => {
    leaveCorn();
    corn.classList.add('pecked');
    const spot = corn.querySelector('svg').getBoundingClientRect();
    // Come up beside the kernels so the beak is visible in profile. The
    // extra reach accounts for the opening bird being shown at 1.42x.
    const aim = spot.left + spot.width/2 - .42*.62*size;
    point({ isPrimary:true, clientX:aim-size*1.05, clientY:spot.top+spot.height/2, buttons:0 });
    meal = { aim, start: performance.now(), clicked:false };
    pressed = 0;
  };
  function scatterCorn() {
    for (const [i,seed] of corn.querySelectorAll('g').entries()) {
      seed.animate([{ translate:'0 0' }, { translate:(i%2 ? -1 : 1)*(i*2)+'px -23px' }, { translate:'0 0' }],
        { duration: 420, delay: 145+i*3, easing:'ease-out' });
    }
  }
  function guide(px,py,wait,peck,follow) {
    point({ isPrimary:true, clientX:px, clientY:py, buttons:0 });
    pressed = held = 0;
    if (wait) guided = { start:performance.now(), px,py,wait,peck,follow };
  }
  const toys = playYard(core, play, running, jump, () => { scroll = -1; wake(); }, guide);
  const updateBarn = barnGames(running, jump, guide);
  let onStage = true;
  const present = () => running() && onStage && (moved || inYard) && !root.classList.contains('night');
  function visibility() {
    clearTimeout(timer);
    cancelFrame(frame);
    last = frame = null;
    wake();
  }
  new IntersectionObserver(([entry]) => {
    onStage = entry.isIntersecting;
    visibility();
  }).observe(document.querySelector('.route'));
  new IntersectionObserver(([entry]) => {
    inYard = entry.isIntersecting;
    root.classList.toggle("at-fence", entry.intersectionRatio > .42);
    visibility();
  }, { threshold: [0, .42] }).observe(document.querySelector('.yard'));

  // Sleep until just before the next display frame that can use the result.
  // New input always wins over the timer, even during a long rest.
  const safeTick = guarded(tick);
  function request() {
    if (present() && !frame) frame = nextFrame(safeTick);
  }
  function wake() {
    dirty = true;
    clearTimeout(timer);
    request();
  }
  function tick(now) {
    frame = null;
    if (!present()) return;
    if (guided || tug || burst || dirty || now + 1 >= due) {
      if (guided) {
        const elapsed = now-guided.start;
        if (elapsed >= guided.wait) {
          x = guided.px; y = guided.py;
          pressed = +guided.peck;
          guided = null;
        } else if (guided.follow) [x,y] = guided.follow(elapsed);
      }
      if (tug) {
        const t = Math.min(1, Math.max(0, now - tug.start)/1300);
        toys.pull(t);
        held = +(t < 1);
        if (!held) tug = null;
      }
      const hanging = tug || toys.pulling;
      if (hanging) [x,y] = toys.hem();
      yard.classList.toggle('hanging', !!hanging);
      let dt = (now - (last ?? now)) / 1000;
      if (meal) {
        if (now - meal.start > 430 && !meal.clicked) {
          meal.clicked = true;
          x = meal.aim;
          pressed = 1;
        }
        if (meal.contact && now - meal.contact < 380) dt *= .44;
        if (now - meal.start > 2650) leaveCorn();
      }
      if (burst) { pressed = 1; burst--; }
      const airborne = hanging || (held && blocks.dragging);
      if (!airborne) y = sceneryArt.feet(x,y,size*.2);
      joinFamily();
      const delay = core.step(slot, dt, x, y, held, pressed, scroll, w, h, moved ? density : 3);
      last = now;
      due = now + delay * 1000;
      const action = core.action(slot);
      let squawk = false;
      for (let cue; (cue = core.take_cue(slot)) !== -1n;) {
        if (meal?.clicked && !meal.contact && Number(cue >> 32n) === 1) {
          meal.contact = now;
          scatterCorn();
        }
        if (Number(cue >> 32n) === 2) squawk = true;
        if (!root.classList.contains('night')) play(cue);
      }
      toys.react(action, squawk);
      dirty = false;
      pressed = scroll = 0;
      paint(layout, airborne);
      if (core.count(slot)) {
        let lead = 0;
        while (lead+1 < core.count(slot) && core.id(slot,lead) !== core.leader(slot)) lead++;
        const width = core.width(slot, lead);
        const cx = core.left(slot, lead) + width / 2;
        const feet = core.top(slot, lead) + width * .72;
        if (!root.classList.contains('journey')) yard.style.zIndex = Math.round(1000*feet/h);
        blocks.pass(cx, feet, moved, core.action(slot));
      }
      layout = false;
      root.classList.add('playing');
    }
    const wait = due - performance.now();
    if (!guided && !tug && !burst && wait > 18) timer = setTimeout(request, wait - 10);
    else request();
  }
  function state() {
    if (failed) return;
    clearTimeout(timer);
    cancelFrame(frame);
    frame = last = null;
    held = pressed = scroll = burst = 0;
    guided = tug = null;
    layout = true;
    root.classList.toggle('paused', paused);
    yard.hidden = paused;
    if (paused) root.classList.remove('playing');
    corn.disabled = !running();
    calls.stop();
    if (!running()) {
      audio.stop();
      leaveCorn();
    }
    blocks.state();
    toys.state();
    updateBarn();
    updatePreview();
    demo.update(paused);
    updateScenes(paused);
    updateYard();
    updateChicks();
    wake();
  }
  // Where the pointer would be for her to stand in the opening view.
  function home() {
    const r = perch.getBoundingClientRect();
    return [w * (w<h ? .36 : .5) + size * .62, (root.classList.contains('journey') ? 0 : scrollY) + r.top + r.height * .8];
  }
  function fit() {
    if (failed) return;
    layout = true;
    w = root.clientWidth;
    h = innerHeight;
    density = Math.min(1.5, devicePixelRatio);
    size = parseFloat(getComputedStyle(root).getPropertyValue('--bird'));
    // Allow for the whole three-bird-height tile, including an upright
    // rooster's tail. Keep the passing family within one sixth of the view.
    root.style.setProperty('--passing-scale', Math.min(1, h/(18*size)));
    if (meal) leaveCorn();
    if (!moved) [x, y] = home();
    x = Math.min(w - 1, x);
    y = Math.min(h - 12, Math.max(size, y));
    core.choose(slot, choice, size === 84);
    wake();
  }
  function point(e) {
    if (!running() || !e.isPrimary || e.target?.closest('.utilities, .listen')) return;
    if (e.target?.closest('#corn')) return;
    if (guided && e.type === 'pointermove' && !e.buttons) return;
    if (tug) toys.pull(1);
    guided = tug = null;
    if (meal) leaveCorn();
    if (!moved) root.classList.add('moved');
    moved = true;
    x = e.clientX;
    // Leave the head visible even when pointing at the very top of the page.
    y = Math.max(size * .86, e.clientY);
    held = e.buttons & 7;
    wake();
  }
  const passive = { passive: true };
  let keyboardScroll = false;
  addEventListener('keydown', e => {
    keyboardScroll = ['PageDown', 'PageUp', 'Home', 'End', 'ArrowDown', 'ArrowUp', ' '].includes(e.key);
  });
  addEventListener('click', e => {
    if (e.detail || !running() || !e.target.closest('.block, #line, #pinwheel')) return;
    const rect = e.target.getBoundingClientRect();
    point({ isPrimary: true, clientX: rect.left + rect.width*.5, clientY: rect.top + rect.height*.5, buttons: 0 });
    if (e.target.closest('#line')) tug = { start:performance.now() };
    else pressed = 1;
  });
  addEventListener('pointermove', e => { if (e.pointerType !== 'touch' || e.target.closest('#line')) point(e); }, passive);
  addEventListener('pointerdown', e => {
    keyboardScroll = false;
    if (!e.target.closest('.listen, .utilities')) calls.stop();
    if ((e.pointerType === 'touch' && !toys.pulling) || !e.isPrimary || e.target.closest('.utilities, .listen')) return;
    point(e);
    pressed |= held;
  }, passive);
  addEventListener('pointerup', e => {
    if (!e.isPrimary) return;
    // Ending a drag over a control still releases the bird.
    if (e.target.closest('.utilities, .listen, #corn')) return release();
    point(e);
    // Native pans cancel the pointer, so only a completed tap gets a peck.
    if (e.pointerType === 'touch') pressed |= 1;
  }, passive);
  // Safari on iOS shows a press only on pages that listen for touches.
  addEventListener('touchstart', () => {}, passive);
  function release() { held = 0; wake(); }
  addEventListener('pointercancel', release, passive);
  addEventListener('blur', release);
  addEventListener('wheel', e => {
    keyboardScroll = false;
    if (!running() || e.ctrlKey) return;
    scroll -= (e.deltaY || e.deltaX) / (e.deltaMode ? 1 : 100);
    wake();
  }, passive);
  let previous = scrollY;
  addEventListener('scroll', () => {
    calls.stop();
    if (meal) leaveCorn();
    guided = null;
    if (!moved && running() && scrollY > innerHeight * .4) {
      root.classList.add('moved');
      moved = true;
      x = w*.37; y = h*.72;
      wake();
    }
    if (running()) wake();
    if ((touch.matches || keyboardScroll) && running()) {
      layout = true;
      scroll += (previous - scrollY) / 100;
      wake();
    }
    previous = scrollY;
  }, { passive: true, capture: true });
  addEventListener('resize', fit);
  document.addEventListener('toggle', () => { layout = true; wake(); }, true);
  document.fonts.ready.then(fit);
  document.addEventListener('visibilitychange', state);
  reduced.onchange = () => { paused = reduced.matches; state(); };
  pause.onclick = () => {
    // Explicit film playback can run alone, including under reduced motion.
    if (paused && calls.active) return calls.stop();
    if (paused && demo.playing()) return demo.stop();
    paused = !paused;
    state();
  };
  picker.onchange = e => {
    choice = +e.target.value;
    calls.choose(choice);
    family = false;
    perch.src = e.target.nextElementSibling.src;
    perch.alt = e.target.getAttribute('aria-label');
    core.choose(slot, choice, size === 84);
    wake();
  };
  picker.disabled = false;
  root.classList.add('ready');
  fit();
  state();
}

// With scripting disabled, an unsupported browser or a failed fetch, visitors
// still get the complete static page with all twelve pictures.
load().catch(error => {
  reportError(error);
  fallback();
});
