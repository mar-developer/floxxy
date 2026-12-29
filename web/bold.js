// Coordinates are relative to the yard. A resting cutout has no simulation.
// Once dislodged it gets a round collision hull, spin and a spring home.
function looseLetters(running, startle) {
  const stage = document.querySelector('.yard');
  const reset = document.querySelector('#reset');
  const pieces = [...stage.querySelectorAll('.block')].map(el => ({ el }));
  let w, h, r, top, floor, frame, last, touched, grip, pending, visible, impact = 0, safeUntil = 0;
  function clear() {
    stage.classList.remove('tossing');
    safeUntil = performance.now() + 900;
    cancelFrame(frame);
    last = frame = grip = pending = null;
    for (const p of pieces) {
      p.el.classList.remove('grip');
      p.el.style.transform = '';
      p.loose = false;
      p.x = p.homeX; p.y = p.homeY;
    }
    if (reset.lastElementChild.textContent !== 'Throw a letter') reset.lastElementChild.textContent = 'Throw a letter';
  }
  function measure() {
    clear();
    const box = stage.getBoundingClientRect();
    w = box.width; h = box.height; top = box.top + (root.classList.contains('journey') ? 0 : scrollY);
    for (const p of pieces) {
      const a = p.el.getBoundingClientRect();
      r = p.el.offsetWidth * .49;
      p.x = p.homeX = a.left + a.width / 2 - box.left;
      p.y = p.homeY = a.top + a.height / 2 - box.top;
    }
    // Even the corner of a spinning letter must clear both footer controls.
    const foot = reset.parentElement.getBoundingClientRect();
    floor = foot.top - box.top - Math.hypot(pieces[0].el.offsetWidth, pieces[0].el.offsetHeight) / 2 - 6;
  }
  function wake() {
    if (!frame && visible && running()) frame = nextFrame(tick);
  }
  function fling(p, vx, vy) {
    stage.classList.add('tossing');
    Object.assign(p, { loose: true, vx, vy, spin: vx * 70 / r, angle: p.loose ? p.angle : 0 });
    if (reset.lastElementChild.textContent !== 'Reset letters') reset.lastElementChild.textContent = 'Reset letters';
    touched = performance.now();
    wake();
  }
  function lob(p) { fling(p, (p.x < w/2 ? 1 : -1) * w * .46, -h * .84); }
  function tick(now) {
    frame = null;
    if (!visible || !running()) return;
    const dt = Math.min(.034, (now - (last ?? now - 16)) / 1000);
    last = now;
    const returning = !grip && now - touched > 3300;
    if (returning && now - touched > 3910) return clear();
    for (const p of pieces) {
      if (!p.loose || p === grip) continue;
      if (returning) {
        const k = 1 - Math.exp(-dt * 11);
        p.x += (p.homeX - p.x) * k;
        p.y += (p.homeY - p.y) * k;
        p.angle -= ((p.angle % 360 + 540) % 360 - 180) * k;
        continue;
      }
      p.vy += h * 3.6 * dt;
      p.x += p.vx * dt; p.y += p.vy * dt;
      p.angle += p.spin * dt;
      if (p.x < r || p.x > w-r) { p.vx *= -.68; p.spin *= -.7; }
      if (p.y < r) p.vy = Math.abs(p.vy);
      if (p.y > floor) {
        if (p.vy > h && now > impact) { startle(); impact = now + 1600; }
        p.vy *= -.46;
        p.vx *= .84;
        p.spin *= .8;
      }
      p.x = Math.max(r, Math.min(w-r, p.x));
      p.y = Math.max(r, Math.min(floor, p.y));
    }
    if (!returning) for (const p of pieces) {
      if (!p.loose) continue;
      for (const q of pieces) {
        if (p === q || q === grip) continue;
        const dx = q.x - p.x, dy = q.y - p.y;
        const d = Math.hypot(dx,dy) || .1;
        if (d >= 2*r) continue;
        if (!q.loose) fling(q, dx * 2, -h*.31);
        const a = p === grip ? 1 : .5;
        const impulse = Math.max(0, (dx*(p.vx-q.vx) + dy*(p.vy-q.vy))/d) * 1.42;
        for (const [body, fraction] of [[q,a],[p,a-1]]) {
          body.x += dx/d * (2*r-d)*fraction; body.y += dy/d * (2*r-d)*fraction;
          body.vx += dx/d * impulse*fraction; body.vy += dy/d * impulse*fraction;
        }
      }
    }
    for (const p of pieces) if (p.loose) {
      if (grip !== p && !returning) {
        p.x = Math.max(r,Math.min(w-r,p.x));
        p.y = Math.max(r,Math.min(floor,p.y));
      }
      p.el.style.transform = `translate(${p.x-p.homeX}px,${p.y-p.homeY}px) rotate(${p.angle}deg)`;
    }
    if (!grip || now - touched < 1800 && pieces.some(p => p.loose && p !== grip)) wake();
  }
  for (const p of pieces) {
    const el = p.el;
    function grab() {
      el.classList.add('grip');
      grip = p;
      fling(p,0,0);
    }
    el.onpointerdown = e => {
      if (!running() || grip || !e.isPrimary || e.button) return;
      el.setPointerCapture(e.pointerId);
      Object.assign(p,{ mx:e.clientX, my:e.clientY, time:e.timeStamp, dragged:false });
      if (e.pointerType === 'touch') pending = p;
      else grab();
    };
    el.onpointermove = e => {
      if (!e.isPrimary || (p !== grip && p !== pending)) return;
      const dx = e.clientX-p.mx, dy = e.clientY-p.my;
      // A swipe along the walk belongs to the page. In the stacked
      // layout the browser already takes vertical pans.
      if (p === pending) {
        if (Math.hypot(dx,dy) < 10) return e.stopPropagation();
        pending = null;
        if (root.classList.contains('journey') && Math.abs(dy) <= Math.abs(dx)*1.4) return;
        grab();
      }
      if (e.pointerType === 'touch') e.stopPropagation();
      if (!p.dragged && Math.hypot(dx,dy) < 4) return;
      const k = Math.min(1000/Math.max(12,e.timeStamp-p.time), 2*h/Math.hypot(dx,dy));
      p.x = Math.max(r, Math.min(w-r, p.x+dx));
      p.y = Math.max(r, Math.min(floor, p.y+dy));
      Object.assign(p,{ mx:e.clientX, my:e.clientY, time:e.timeStamp, dragged:true });
      fling(p, dx*k, dy*k);
    };
    el.onlostpointercapture = e => {
      if (!e.isPrimary) return;
      if (p === pending) pending = null;
      if (p !== grip) return;
      grip = null;
      el.classList.remove('grip');
      if (!p.dragged) lob(p);
      else if (e.timeStamp-p.time > 90) fling(p,0,0);
      else fling(p,p.vx,p.vy);
    };
    el.onclick = e => { if (!e.detail) lob(p); };
  }
  reset.onclick = () => pieces.some(p => p.loose) ? measure() : lob(pieces[2]);
  const resize = new ResizeObserver(measure);
  resize.observe(stage);
  resize.observe(reset.parentElement);
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
    if (!visible) measure();
    else if (pieces.some(p => p.loose)) wake();
  }).observe(stage);
  measure();
  return {
    state() {
      for (const p of pieces) p.el.disabled = !running();
      if (!running()) measure();
    },
    get dragging() { return !!grip; },
    pass(x,y,moved,action) {
      if (!visible || performance.now() < safeUntil || !moved || ![1,2,3].includes(action)) return;
      const side = root.classList.contains('journey');
      for (const p of pieces) {
        if (!p.loose && Math.hypot(x+(side?scrollY:0)-p.x,y+(side?0:scrollY)-top-p.y-28) < r*.98)
          fling(p, (p.x < x ? -1 : 1)*w*.26, -h*.53);
      }
    },
  };
}

// Each gesture can also be played with a tap or with the keyboard.
function playYard(core, play, running, startle, scratchHen, guide) {
  const patch = document.querySelector('#try');
  const [line, sack, wheel, dig] = patch.querySelectorAll('button');
  const toys = [line, sack, wheel, dig];
  const discovery = patch.querySelector('#discovery');
  const scatter = patch.querySelector('.scatter');
  const washing = [...line.querySelectorAll('.washing')];
  const rope = line.querySelector('path');
  const feeder = patch.querySelector('.scramble');
  const pair = [...patch.querySelectorAll('.scene')].map(layer => player(core, layer, 900, 240, play));
  const moves = new Set();
  let lastDig = -Infinity;
  let visible = false, hold, w, h, anchors, lastShake = -Infinity;
  function state() {
    const on = running() && visible;
    for (const toy of toys) toy.disabled = !running();
    for (const bird of pair) bird.visible(on);
    for (const a of moves) on ? a.play() : a.pause();
    if (!on && hold) { hold = null; hang(); }
  }
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
    state();
  }).observe(patch);
  function toss(el, frames, duration, delay = 0) {
    const anim = el.animate(frames, { duration, delay, fill: 'backwards', easing: 'cubic-bezier(.23,.62,.35,1)' });
    moves.add(anim);
    anim.onfinish = anim.oncancel = () => moves.delete(anim);
    return anim;
  }
  function found(toy, text) {
    if (toy.classList.contains('found')) return;
    toy.classList.add('found');
    discovery.textContent = text;
  }
  function confetti(feathers) {
    const kind = feathers ? 'quill' : 'kernel';
    scatter.querySelectorAll('.' + kind).forEach(el => el.remove());
    const rect = patch.getBoundingClientRect();
    const source = (feathers ? wheel : sack).getBoundingClientRect();
    const box = feeder.getBoundingClientRect();
    const x0 = source.left - rect.left + source.width * .5;
    const y0 = source.top - rect.top + source.height * (feathers ? .4 : .1);
    for (let i = 0; i < 22; i++) {
      const bit = document.createElement('i');
      bit.className = kind;
      scatter.append(bit);
      // Use the same coordinates as the three beaks, including when
      // the feeding patch is wider than a phone.
      const spot = [349,456,553][i%3];
      const x = feathers ? rect.width*Math.random() : box.left-rect.left+box.width*(spot+Math.random()*36-18)/900;
      const y = feathers ? rect.height*.95 : box.top-rect.top+box.height*(161+Math.random()*10)/240;
      const at = (x,y,a) => `translate(${x}px,${y}px) rotate(${a}deg)`;
      const end = at(x,y,i*39);
      bit.style.transform = end;
      const anim = toss(bit, [
        { transform: at(x0,y0,0) },
        { transform: at((x+x0)/2, y0 - (Math.random()+.25)*rect.height*(feathers ? .4 : .16), i*20), offset:.44 },
        { transform: end, opacity: feathers ? 0 : 1 }
      ], (feathers ? 1800 : 600) + Math.random()*450, i*12);
      if (feathers) anim.addEventListener('finish', () => bit.remove());
    }
  }
  sack.onclick = () => {
    found(sack,'Two chickens run over to peck the grain.');
    toss(sack, ['none','rotate(65deg)','rotate(-12deg)','none'].map(transform => ({ transform })), 740);
    confetti(false);
    const r = feeder.getBoundingClientRect();
    guide(r.left + r.width*349/900, r.top + r.height*166/240, 950, true);
    pair.forEach((bird,i) => {
      bird.start({
        bird: i ? 3 : 2, duration: 4.8,
        sample(t, prev) {
          const home = i ? 900 : 0;
          const x = t < .22 + i*.18 || t > 3.65 ? home : i ? 553 : 456;
          return { x, y: 166, pressed: +[1.46,2.38,3.13].some(a => prev < a && t >= a) };
        },
        finish() { bird.stop(); },
      });
    });
  };
  function blow() {
    if (performance.now() - lastShake < 800) return;
    lastShake = performance.now();
    found(wheel,'The pinwheel spins and feathers fly.');
    toss(wheel.querySelector('svg'), [{ transform: 'rotate(0)' }, { transform: 'rotate(1260deg)' }], 2000);
    confetti(true);
  }
  wheel.onclick = () => { blow(); startle(); };
  function scratch() {
    lastDig = performance.now();
    found(dig,'She scratches up a worm.');
    toss(dig.querySelector('.worm'), ['translateY(75px)','translateY(-9px) rotate(4deg)','rotate(-6deg)','none']
      .map(transform => ({ transform })), 690);
  }
  dig.onclick = () => {
    const r = dig.getBoundingClientRect();
    guide(r.left - 9, r.top + r.height*.66, 0, false);
    scratch();
    scratchHen();
  };
  function hang(dx = 0, dy = 0) {
    const sag = h * .3 + dy;
    rope.setAttribute('d', `M0 0Q${w*.5+2*dx} ${sag*2} ${w} 0`);
    washing.forEach((item,i) => {
      const t = anchors[i], k = 4*t*(1-t);
      item.style.top = k*sag + 'px';
      item.style.transform = `translateX(${dx*k}px) rotate(${(1-2*t)*dy*.32}deg)`;
    });
    line.querySelector('span').style.transform = `translate(${dx}px,${dy}px)`;
  }
  new ResizeObserver(() => {
    w = line.clientWidth; h = line.clientHeight;
    rope.parentElement.setAttribute('viewBox', '0 0 ' + w + ' ' + h);
    anchors = washing.map(item => parseFloat(getComputedStyle(item).left) / w);
    hang();
  }).observe(line);
  function release() {
    const dx = hold?.dx || 0, dy = hold?.dy || h*.45;
    hold = null;
    found(line,'She hangs on as the washing line stretches.');
    hang();
    washing.forEach((item,i) => {
      const t = anchors[i], k = 4*t*(1-t);
      toss(item, [1,-.62,.3,-.16,0].map(a => ({
        transform: `translate(${dx*k*a}px,${dy*k*a}px) rotate(${(1-2*t)*a*35}deg)`,
      })), 960, Math.abs(2-i)*28);
    });
    toss(rope.parentNode, [1,-.62,.3,-.16,0].map(a => ({
      transform: `scaleY(${1+dy*a/(h*.3)})`, transformOrigin: 'top',
    })), 960);
  }
  line.onpointerdown = e => {
    if (!e.isPrimary || e.button || line.disabled) return;
    if (e.pointerType === 'touch' && !e.target.closest('.shirt')) return;
    line.setPointerCapture(e.pointerId);
    hold = { x:e.clientX, y:e.clientY };
  };
  line.onpointermove = e => {
    if (!hold || !e.isPrimary) return;
    hold.dx = Math.max(-w*.14, Math.min(w*.14,e.clientX-hold.x));
    hold.dy = Math.max(-h*.5, Math.min(h*.85,e.clientY-hold.y));
    hang(hold.dx, hold.dy);
  };
  line.onlostpointercapture = () => { if (hold) release(); };
  line.onclick = e => { if (!e.detail) release(); };
  return {
    state,
    hem() {
      const r = washing[2].getBoundingClientRect();
      return [r.left+r.width*.5,r.bottom-r.height*.12];
    },
    get pulling() { return !!hold; },
    pull(t) {
      if (t >= 1) return release();
      hang(0,h*.56*Math.min(1,t/.55));
    },
    react(action, squawk) {
      if (!visible || !running()) return;
      if (squawk && action === 7) {
        const r = wheel.getBoundingClientRect();
        if (r.left >= 0 && r.right <= innerWidth && r.bottom > 0 && r.top < innerHeight) blow();
      }
      if (action === 8 && performance.now()-lastDig > 1050) {
        const center = dig.getBoundingClientRect();
        if (center.left > 0 && center.right < innerWidth && center.top > 0 && center.bottom < innerHeight) scratch();
      }
    },
  };
}

// The visitor's own bird takes both cues. Keep the note pinned while
// the butterfly flies and send the live pointer along its projected path.
function barnGames(running, jump, guide) {
  const barn = document.querySelector('#barn');
  const door = document.querySelector('#knock');
  const bug = document.querySelector('#butterfly');
  const wing = bug.querySelector('svg');
  const sign = door.querySelector('span');
  const prompts = ['Tap the door four times fast. She’ll jump!', 'Three more!', 'Two more!', 'Once more!', 'Close the barn'];
  let count = 0, visible = false, flight, nudge, reset;
  function show(n) {
    clearTimeout(reset);
    count = n;
    sign.textContent = prompts[count];
    door.setAttribute('aria-label', sign.textContent);
    door.classList.toggle('open', n === 4);
    barn.classList.toggle('open', n === 4);
  }
  function state() {
    bug.disabled = door.disabled = !running();
    if (visible && running()) return;
    if (count < 4) show(0);
    flight?.cancel();
    nudge?.cancel();
  }
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
    state();
  }).observe(barn);
  door.onclick = () => {
    show((count+1)%5);
    nudge?.cancel();
    nudge = sign.animate([{ scale: '1.12', rotate: '4deg' },{}],230);
    if (!count) return;
    // One second between knocks also allows a switch or keyboard press.
    if (count < 4) reset = setTimeout(() => show(0), 1000);
    const r = barn.getBoundingClientRect();
    guide(r.left + r.width*.45, r.top + r.height*.85, 0, false);
    if (count === 4) jump();
  };
  bug.onclick = () => {
    flight?.cancel();
    const from = wing.getBoundingClientRect(), r = barn.getBoundingClientRect();
    const path = [[.81,.47],[.71,.6],[.61,.52],[.44,.7],[.27,.6],[.24,.82]];
    const keys = path.map(([u,v],i) => ({
      transform: `translate(${r.left-from.left-from.width/2+u*r.width}px,${r.top-from.top-from.height/2+v*r.height}px) rotate(${i%2 ? 20 : -24}deg)`,
      offset: (i+1)*.105,
    }));
    flight = wing.animate([{ transform:'none' },...keys,{...keys.at(-1),offset:.87},{transform:'none'}], 4200);
    guide(r.left + r.width*.24, r.top + r.height*.82, 3000, true, t => {
      // The frame timestamp can predate a press in the same refresh.
      const step = Math.floor(Math.max(0,t)/441);
      const [u,v] = path[Math.min(path.length-1, step)];
      return [r.left+r.width*u, r.top+r.height*Math.max(v+.09,u < .67 ? .84 : .64)];
    });
  };
  return state;
}
