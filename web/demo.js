// The poster is the only media loaded until the screen comes into view.
function desktopDemo() {
  const screen = document.querySelector('#demo .display');
  const video = screen.querySelector('video');
  const captions = subtitles(video, document.querySelector('#demo .subtitles'));
  const controls = document.querySelector('#demo .transport');
  const play = controls.querySelector('.play');
  const volume = controls.querySelector('.volume');
  const progress = controls.querySelector('progress');
  let coverage = 0, stopped = false, pagePaused = false, requested = false;

  function status() {
    play.textContent = video.ended ? 'Replay' : video.paused ? 'Play' : 'Pause';
    play.classList.toggle('playing', !video.paused);
    pause.title = pause.textContent = pagePaused && video.paused ? 'Play' : 'Pause';
  }
  function syncSound() {
    const enabled = sound.getAttribute('aria-checked') === 'true';
    volume.hidden = sound.hidden;
    volume.disabled = sound.disabled;
    if (enabled) {
      volume.classList.remove('invite');
      volume.removeAttribute('aria-describedby');
      volume.setAttribute('aria-label', 'Sound');
    }
    if (!volume.classList.contains('invite')) {
      volume.querySelector('span').textContent = enabled ? 'Sound on' : 'Sound off';
    }
    volume.setAttribute('aria-checked', enabled);
    video.muted = !enabled;
  }
  function update() {
    // A visitor can reach the button before enough of the monitor is in
    // view for autoplay. Honour that press while the film is visible.
    if (coverage < .01 || document.hidden || stopped || video.ended ||
        (!requested && (coverage < .6 || pagePaused || reduced.matches))) {
      video.pause();
    } else {
      if (!video.hasAttribute('src')) {
        video.src = video.dataset.src;
        captions.load();
      }
      if (video.paused) video.play().catch(status);
    }
    status();
  }
  function start(restart) {
    stopped = false;
    requested = true;
    if (restart || video.ended) video.currentTime = 0;
    update();
  }
  function stop() {
    stopped = true;
    requested = false;
    video.pause();
    status();
  }
  controls.hidden = false;
  play.onclick = () => video.paused ? start(false) : stop();
  volume.onclick = () => {
    const restart = volume.classList.contains('invite');
    sound.click();
    // Keep the initial unmute and play in the same user gesture.
    syncSound();
    if (restart && !video.muted) start(true);
  };
  video.onplay = video.onpause = video.onended = () => { status(); captions.refresh(); };
  video.onseeking = video.onseeked = captions.refresh;
  video.onplaying = () => video.classList.add('show-frame');
  video.ontimeupdate = () => { progress.value = video.currentTime / video.duration || 0; };
  video.onerror = () => {
    controls.hidden = true;
    stop();
    video.classList.remove('show-frame');
    captions.refresh();
  };
  syncSound();
  new MutationObserver(syncSound).observe(sound, {attributes:true, attributeFilter:['aria-checked','disabled']});
  new IntersectionObserver(([entry]) => {
    coverage = entry.intersectionRatio;
    if (coverage < .01) requested = false;
    update();
  }, { threshold: [.01, .6] }).observe(screen);
  return {
    playing: () => !video.paused,
    stop,
    update(paused) {
      if (pagePaused !== paused) requested = false;
      pagePaused = paused;
      update();
    },
  };
}

// Metadata tracks never put native captions on the desktop. Let the
// browser parse WebVTT and use the same media clock for the spoken word.
function subtitles(video, strip) {
  const track = video.querySelector('track');
  const line = strip.firstElementChild;
  let cues = [], words = [], cue, spans, lit, frame;

  function paint() {
    const time = video.currentTime;
    const next = !video.ended && !video.error && cues
      .find(c => time >= c.startTime && time < c.endTime);
    // Fade ink and paper together only before a gap or the end card.
    // Pausing or seeking back into the line restores its full contrast.
    const fading = next && !video.paused && next.endTime - time <= .12 &&
      !cues.some(c => c.startTime === next.endTime);
    line.classList.toggle('fading', Boolean(fading));
    if (cue !== next) {
      cue = next;
      line.replaceChildren();
      lit = null;
      if (!cue) return;
      // Keep line breaks and spacing from the file. The words use a
      // zero-based cue number, while the WebVTT identifiers start at one.
      const timed = words.filter(w => w.cue === Number(cue.id) - 1);
      if (timed.map(w => w.text).join(' ') !== cue.text.replace(/\s+/g, ' ')) {
        line.textContent = cue.text;
        spans = [];
        return;
      }
      spans = [];
      for (const part of cue.text.split(/(\s+)/)) {
        if (/^\s+$/.test(part)) line.append(part);
        else {
          const span = document.createElement('span');
          span.textContent = part;
          line.append(span);
          // As in the narrated master, hold the colour between words
          // until the next starts. Release the last word at its own end.
          const i = spans.length;
          spans.push({ span, start: timed[i].start, end: timed[i + 1]?.start ?? timed[i].end });
        }
      }
    }
    if (!cue) return;
    const word = spans.find(w => time >= w.start && time < w.end);
    if (lit !== word) {
      lit?.span.classList.remove('spoken');
      word?.span.classList.add('spoken');
      lit = word;
    }
  }
  function refresh() {
    cancelFrame(frame);
    paint();
    if (!video.paused && !video.ended && !video.error && !document.hidden) frame = nextFrame(refresh);
  }
  async function load() {
    track.onload = () => {
      cues = Array.from(track.track.cues);
      refresh();
    };
    track.track.mode = 'hidden';
    track.src = track.dataset.src;
    let times;
    try {
      if (strip.dataset.words) {
        const response = await fetch(strip.dataset.words);
        if (!response.ok) return;
        times = (await response.json()).words;
      } else {
        times = JSON.parse(document.querySelector('#word-times')?.textContent ?? 'null');
      }
    } catch {
      return; // The track alone provides plain subtitles.
    }
    if (Array.isArray(times) && times.every(w => Number.isFinite(w?.start) && Number.isFinite(w.end))) {
      words = times;
      cue = null;
      refresh();
    }
  }
  return { load, refresh };
}
