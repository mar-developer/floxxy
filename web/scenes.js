// A fixed logical viewport gives every phone the same pointer path.
// Suspend the clock when out of view, including midway through a hatch.
function player(core, layer, w, h, play) {
  const slot = core.launch(0);
  const paint = pictures(core, slot, layer, w);
  let film, visible = false, paused = false, first = false, elapsed, last, due, timer, frame, density;
  function ready() {
    return film && visible && !paused && !document.hidden;
  }
  function cancel() {
    clearTimeout(timer);
    cancelFrame(frame);
    last = null;
  }
  const safeStep = guarded(step);
  function request() {
    if (ready()) frame = nextFrame(safeStep);
  }
  function refresh() {
    cancel();
    due = 0;
    request();
  }
  function step(now) {
    if (!ready() && !first) return;
    if (now + 1 >= due) {
      const dt = Math.min(.1, (now - (last ?? now)) / 1000);
      const previous = elapsed;
      elapsed += dt;
      last = now;
      const { x, y, held = 0, pressed = 0, scroll = 0 } = film.sample(elapsed, previous);
      if (!layer.classList.contains('started')) {
        // Start at the end of foraging. Run the intervening Quick rest
        // samples at thumbnail resolution and discard their inaudible cues.
        for (let i = 0; i < film.skip; i++) {
          core.step(slot, .1, x, y, 0, 0, 0, w, h, .05);
          while (core.take_cue(slot) !== -1n) { /* pre-roll */ }
        }
        layer.classList.add('started');
      }
      due = now + 1000 * core.step(slot, dt, x, y, held, pressed, scroll, w, h, density);
      paint(false);
      for (let cue; (cue = core.take_cue(slot)) !== -1n;) {
        play(cue);
        film.cue?.(Number(cue >> 32n), elapsed);
      }
      if (elapsed >= film.duration) {
        film.finish();
        if (!film?.loop) {
          film = null;
          return;
        }
        film.duration = Infinity;
      }
      if (elapsed >= film.until) {
        film = null;
        return;
      }
    }
    const wait = due - performance.now();
    if (wait > 18) timer = setTimeout(request, wait - 10);
    else request();
  }
  return {
    refresh,
    // Draw how the scene begins, so that nothing changes when it starts.
    prime() {
      if (!film || paused || elapsed) return;
      first = true;
      due = 0;
      safeStep(performance.now());
      first = false;
      cancel();
    },
    visible(value) {
      visible = value;
      refresh();
    },
    pause(value) {
      paused = value;
      refresh();
    },
    start(sequence) {
      core.restart(slot);
      core.choose(slot, sequence.bird ?? 0, true);
      density = Math.min(3.2, Math.max(1, layer.clientWidth / w * devicePixelRatio));
      elapsed = 0;
      paused = false;
      film = sequence;
      layer.classList.remove('started');
      refresh();
    },
    stop() {
      cancel();
      film = null;
      layer.classList.remove('started');
    },
  };
}

function scenes(core, play, paused, visibility) {
  const nest = document.querySelector('#nest');
  const watch = document.querySelector('#watch');
  const night = player(core, nest, 264, 218, play);
  const sky = heavens(paused);
  let finished = false;
  function begin() {
    if (finished) sky.hide();
    finished = false;
    watch.hidden = true;
    nest.setAttribute('aria-label', 'Ruby settles down to sleep');
    night.start({
      skip: 298, duration: 14, loop: true,
      sample: () => ({ x: 198, y: 175 }),
      cue(sound, time) {
        if (sound === 7) nest.setAttribute('aria-label', 'Ruby has laid an egg');
        if (sound === 5) {
          sky.hatch();
          nest.setAttribute('aria-label', 'A chick has hatched beside Ruby');
          // One hatch is the whole story. Rest before she could lay again.
          this.until ??= time + 11;
        }
      },
      finish() {
        finished = true;
        watch.textContent = 'Watch again';
        watch.hidden = false;
        // An explicit request under reduced motion plays just one sequence.
        if (paused) night.pause(true);
      },
    });
  }
  watch.onclick = () => {
    // On a short screen the replay button can be visible without the hen.
    if (walk.form !== 'held') nest.scrollIntoView({ block: 'center' });
    // The stars are out already.
    finished = false;
    begin();
  };
  if (!paused) begin();

  // The page's hen leaves as the sleeping one comes into sight, so the view
  // never holds both, and never neither while the yard is still on screen.
  const body = document.createElement('div');
  body.className = 'body';
  nest.append(body);
  new IntersectionObserver(([entry]) => {
    root.classList.toggle('night', entry.isIntersecting);
    visibility();
  }).observe(body);

  // Require 60% of the picture or 60% of a short viewport, whichever fits.
  // Don't restart a finished scene just because its visible share fluctuates.
  let observer, away = true, shown = false;
  function observeNest() {
    observer?.disconnect();
    const threshold = .6 * Math.min(1, innerHeight / nest.clientHeight);
    observer = new IntersectionObserver(entries => {
      for (const entry of entries) {
        const visible = entry.intersectionRatio >= threshold;
        if (entry.isIntersecting) {
          if (away && finished && !paused) begin();
          if (!visible) night.prime();
        }
        away = !entry.isIntersecting;
        night.visible(visible);
        sky.run((shown = visible) && !paused);
      }
    }, { threshold: [0, threshold] });
    observer.observe(nest);
  }
  new ResizeObserver(observeNest).observe(nest);
  addEventListener('resize', observeNest);
  return nextPaused => {
    if (nextPaused !== paused) {
      paused = nextPaused;
      if (!paused && !nest.classList.contains('started')) begin();
      night.pause(paused);
      sky.run(shown && !paused);
    }
    night.refresh();
  };
}

// A pair run a short lap when their patch enters the view. One follows
// the other's trail. A nearby pointer sends them skittering to a new spot.
// These are independent catalogue chicks, separate from the hen's family.
function foragers(core, running) {
  const rows = [
    ['.yard',  [5,8],  [[.22,.74],[.3,.72],[.34,.79],[.23,.8]]],
    ['#try',   [11,2], [[.84,.75],[.72,.65],[.61,.61],[.76,.71]]],
    ['#barn',  [8,5],  [[.62,.77],[.77,.67],[.82,.77],[.67,.82]]],
    ['#get',   [2,11], [[.43,.9],[.56,.88],[.5,.93],[.57,.95]]],
  ];
  const patches = rows.map(([selector,ids,path]) => {
    const ground = document.querySelector(selector);
    const birds = ids.map((id,i) => {
      const layer = document.createElement('div');
      layer.className = 'forager';
      layer.setAttribute('aria-hidden','true');
      ground.append(layer);
      const slot = core.launch(id*31+i);
      core.choose(slot,id,false);
      return { slot, layer, paint:pictures(core,slot,layer,0,ground), x:0, y:0 };
    });
    return { ground, birds, path, visible:false, elapsed:0 };
  });
  let frame, timer, last;
  function stop() {
    clearTimeout(timer);
    cancelFrame(frame);
    frame = last = null;
  }
  function active(patch) { return patch.visible && patch.width && patch.height && patch.elapsed < 8; }
  function wake() {
    if (!running() || !patches.some(active)) return stop();
    clearTimeout(timer);
    if (!frame) frame = nextFrame(tick);
  }
  const tick = guarded(now => {
    frame = null;
    if (!running()) return;
    const dt = Math.min(.09,(now-(last??now))/1000);
    last = now;
    for (const patch of patches) {
      if (!active(patch)) continue;
      const {birds,path,width,height,ground} = patch;
      patch.elapsed += dt;
      birds.forEach((bird,i) => {
        const t = Math.max(0,patch.elapsed - i*.4);
        const [u,v] = path[Math.min(3,Math.floor(t/2))];
        let x = u*width-i*38, y = v*height+i*17;
        if (patch.escape && t < 2) {
          x = patch.escape.x-i*36;
          y = patch.escape.y+i*15;
        }
        y = sceneryArt.feet(x,y,13,ground);
        const press = t%2 >= 1.35 && (t-dt)%2 < 1.35;
        core.step(bird.slot,dt,x,y,0,+press,0,width,height,Math.min(1.5,devicePixelRatio));
        while (core.take_cue(bird.slot) !== -1n) { /* silent background birds */ }
        bird.paint();
        const side = core.width(bird.slot,0);
        bird.x = core.left(bird.slot,0)+side*.5;
        bird.y = core.top(bird.slot,0)+side*.72;
        bird.y = sceneryArt.feet(bird.x,bird.y,13,ground);
      });
    }
    // The core can sleep between these brief bursts. No idle animation loop.
    if (patches.some(active)) timer = setTimeout(wake,34);
    else stop();
  });
  const resize = new ResizeObserver(entries => {
    for (const entry of entries) {
      const patch = patches.find(p => p.ground === entry.target);
      patch.width = patch.ground.clientWidth;
      patch.height = patch.ground.clientHeight;
      patch.escape = null;
      patch.elapsed = 0;
    }
    wake();
  });
  const seen = new IntersectionObserver(entries => {
    for (const entry of entries) {
      const p = patches.find(p => p.ground === entry.target);
      p.visible = entry.intersectionRatio > .12;
      if (p.visible) { p.elapsed = 0; p.escape = null; }
    }
    wake();
  }, { threshold:[0,.12] });
  for (const {ground} of patches) {
    resize.observe(ground);
    seen.observe(ground);
    const dodge = e => {
      if (!running()) return;
      const p = patches.find(p => p.ground === ground);
      if (!p.visible || p.elapsed < .5) return;
      const r = ground.getBoundingClientRect(), x = e.clientX-r.left, y = e.clientY-r.top;
      if (!p.birds.some(b => Math.hypot(b.x-x,b.y-y-14)<66)) return;
      p.escape = {
        x: x + (x > r.width*.5 ? -1 : 1)*Math.min(177,r.width*.32),
        y: Math.max(r.height*.5, Math.min(r.height*.86,y+54)),
      };
      p.elapsed = 0;
      wake();
    };
    ground.addEventListener('pointermove',dodge,{passive:true});
    ground.addEventListener('pointerdown',dodge,{passive:true});
  }
  return wake;
}
