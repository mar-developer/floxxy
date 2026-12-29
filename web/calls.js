function audioPlayer(onMute) {
  let context, buffers, loading, enabled = false;
  const sources = new Set();
  function stop() {
    for (const source of sources) source.stop();
    sources.clear();
  }
  function mute() {
    enabled = false;
    sound.setAttribute('aria-checked', 'false');
    stop();
    onMute();
    if (context?.state === 'running') context.suspend();
  }
  async function enable() {
    enabled = true;
    sound.setAttribute('aria-checked', 'true');
    try {
      context ??= new AudioContext();
      const resumed = context.resume();
      loading ??= Promise.all(clips.map(async clip => {
        const buffer = root.classList.contains('preview')
          ? Uint8Array.from(atob(clip), c => c.charCodeAt(0)).buffer
          : await (await fetch(clip + '.mp3')).arrayBuffer();
        return context.decodeAudioData(buffer);
      }));
      [buffers] = await Promise.all([loading, resumed]);
      return enabled;
    } catch {
      mute();
      sound.setAttribute('aria-label', 'Sound unavailable');
      sound.disabled = true;
      sound.textContent = 'No audio';
      document.querySelector('.listen').hidden = true;
      return false;
    }
  }
  if (sound && window.AudioContext) {
    sound.onclick = () => enabled ? mute() : enable();
  } else if (sound) sound.hidden = true;

  const gain = new DataView(new ArrayBuffer(4));
  function play(cue) {
    if (!enabled || !buffers) return;
    const source = context.createBufferSource();
    source.buffer = buffers[Number(cue >> 32n)];
    const volume = context.createGain();
    gain.setUint32(0, Number(cue & 0xffffffffn));
    volume.gain.value = gain.getFloat32(0);
    source.connect(volume).connect(context.destination);
    sources.add(source);
    source.onended = () => sources.delete(source);
    source.start();
    return source;
  }
  return { play, enable, stop };
}

// The picker groups each breed as hen, rooster, chick. Guests join the
// selected bird for calls it can't make, without changing the selection.
function gateCalls(core, audio, running) {
  const button = document.querySelector('#try-me');
  const note = document.querySelector('#call-note');
  const stage = document.querySelector('#solo');
  const name = i => picker.elements[i].parentElement.querySelector('span').textContent;
  let slot, paint, round, next, current, frame, timer;
  function choose(id) {
    stop();
    const hen = id - id % 3, rooster = hen + 1, chick = hen + 2;
    const cluck = [hen, 0, 'cluck'], crow = [rooster, 4, 'crow'], cheep = [chick, 5, 'cheep'];
    round = [
      [cluck, crow, cheep][id % 3], [id, 1, 'peck'], [id, 3, 'flap'],
      id === rooster ? cluck : crow, [hen, 7, 'egg pop'], id === chick ? cluck : cheep,
    ];
    next = 0;
    note.textContent = 'Hear ' + name(id);
  }
  function stop() {
    if (!current) return;
    current = null;
    audio.stop();
    cancelFrame(frame);
    clearTimeout(timer);
    root.classList.remove('calling');
    if (!running()) pause.title = pause.textContent = 'Play';
  }

  // Seek in Quick rest at thumbnail resolution until the actual cue.
  // A burst startles the bird. A sleeping rooster crows on waking.
  function perform([id, clip, label]) {
    const sleep = 13; // Behaviour::Sleep
    slot ??= core.launch(0);
    paint ??= pictures(core, slot, stage, 264);
    core.restart(slot);
    core.choose(slot, id, true);
    let x = 198, cue;
    function step(dt, pressed, density) {
      core.step(slot, dt, x, 175, 0, pressed, 0, 264, 218, density);
      for (let c; (c = core.take_cue(slot)) !== -1n;) {
        if (Number(c >> 32n) === clip) cue = c;
      }
    }
    for (let i = 0; i < 340 && cue === undefined; i++) {
      if (clip === 4 && core.action(slot) === sleep) x = 216;
      step(.1, +(i >= 2 && (clip === 1 || clip === 3)), .02);
    }
    if (cue === undefined) return stop();
    root.classList.add('calling');
    const density = Math.max(1, Math.min(3, devicePixelRatio * stage.clientWidth / 264));
    const still = reduced.matches || !running();
    step(still ? .1 : .01, 0, density);
    paint(false);
    const source = audio.play(cue);
    note.textContent = name(id) + '’s ' + label;
    timer = setTimeout(stop, Math.max(850, source.buffer.duration * 1000 + 70));
    if (still) return;
    let last = performance.now();
    const draw = guarded(now => {
      step(Math.min(.1, Math.max(0, (now - last) / 1000)), 0, density);
      paint(false);
      last = now;
      frame = nextFrame(draw);
    });
    frame = nextFrame(draw);
  }
  button.onclick = async () => {
    if (current) stop();
    else audio.stop();
    // Even a whole lap during the first decode must only play the last tap.
    const call = current = [...round[next]];
    next = (next + 1) % round.length;
    pause.title = pause.textContent = 'Pause';
    if (await audio.enable() && current === call) perform(call);
  };
  choose(0);
  if (sound.hidden) button.parentElement.hidden = true;
  return { choose, stop, get active() { return !!current; } };
}
