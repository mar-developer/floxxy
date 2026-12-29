import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { runInNewContext } from 'node:vm';

test('the butterfly holds its first waypoint when the frame predates the press', () => {
  // Exercise the callback installed by the actual barn button. The first
  // animation frame timestamp can be earlier than the click's performance.now().
  const rect = () => ({ left: 0, top: 0, width: 1000, height: 1000 });
  const wing = { getBoundingClientRect: rect, animate() {} };
  const bug = { querySelector: () => wing };
  const elements = {
    '#barn': { getBoundingClientRect: rect },
    '#knock': { querySelector: () => ({}) },
    '#butterfly': bug,
  };
  const source = readFileSync(new URL('./bold.js', import.meta.url), 'utf8');
  const { barnGames } = runInNewContext(source + '\n({ barnGames })', {
    document: { querySelector: selector => elements[selector] },
    IntersectionObserver: class { observe() {} },
  });
  let follow;
  barnGames(() => true, () => {}, (x, y, wait, peck, callback) => { follow = callback; });
  bug.onclick();
  for (const time of [-16, -.01, 0, 440]) assert.deepEqual([...follow(time)], [810, 640]);
  assert.equal(follow(441)[0], 710);
  assert.equal(follow(2999)[0], 240);
});

test('the first sound press starts the narration, later presses keep the time', () => {
  let enter, sync;
  const pause = {}, play = { classList: { toggle() {} } };
  const classes = new Set(['invite']);
  const volume = {
    classList: { contains: key => classes.has(key), remove: key => classes.delete(key) },
    querySelector: () => volume,
    setAttribute(key, value) { this[key] = String(value); },
    removeAttribute(key) { delete this[key]; },
  };
  const sound = {
    enabled: false,
    getAttribute() { return String(this.enabled); },
    click() { this.enabled = !this.enabled; },
  };
  const track = { dataset: { src: 'demo.vtt' }, track: {} };
  const video = {
    querySelector: () => track,
    paused: true, currentTime: 0, dataset: { src: 'demo.mp4' },
    hasAttribute(key) { return key in this; },
    pause() { this.paused = true; },
    async play() { this.paused = false; },
  };
  const nodes = {
    '#demo .subtitles': { firstElementChild: {}, dataset: {} },
    '#demo .display': { querySelector: () => video },
    '#demo .transport': { querySelector: key => nodes[key] },
    '.volume': volume, '.play': play,
  };
  const document = { querySelector: key => nodes[key] };
  const reduced = { matches: false };
  const player = runInNewContext(readFileSync(new URL('demo.js', import.meta.url), 'utf8') + '\ndesktopDemo()', {
    document, pause, sound, reduced, nextFrame() {}, cancelFrame() {},
    MutationObserver: class { constructor(callback) { sync = callback; } observe() {} },
    IntersectionObserver: class {
      constructor(callback) { enter = intersectionRatio => callback([{intersectionRatio}]); }
      observe() {}
    },
  });
  enter(.2);
  assert.equal(video.src, undefined);
  assert.equal(track.src, undefined);
  enter(1);
  assert.equal(video.src, 'demo.mp4');
  assert.equal(track.src, 'demo.vtt');
  assert.equal(track.track.mode, 'hidden');
  assert.ok(player.playing() && video.muted);
  enter(.4);
  assert.ok(video.paused);
  video.currentTime = 18;
  volume.onclick();
  assert.equal(video.currentTime, 0);
  assert.equal(volume['aria-checked'], 'true');
  assert.ok(player.playing() && sound.enabled && !video.muted);
  enter(1);
  video.currentTime = 7;
  volume.onclick();
  assert.ok(video.muted && !sound.enabled);
  sound.click();
  sync();
  assert.equal(volume.textContent, 'Sound on');
  assert.equal(video.currentTime, 7);
  player.update(true);
  assert.ok(video.paused);
  player.update(false);
  assert.ok(player.playing());
  document.hidden = true;
  player.update(false);
  assert.ok(video.paused);
  document.hidden = false;
  player.update(false);
  assert.ok(player.playing());
  enter(0);
  assert.ok(video.paused);
  reduced.matches = true;
  player.update(true);
  enter(1);
  assert.ok(video.paused);
  play.onclick();
  assert.equal(pause.title, 'Pause');
  player.stop();
  assert.ok(video.paused);
  assert.equal(pause.title, 'Play');
});

test('Try me plays the chosen bird first, shares Sound and cancels stale presses', async () => {
  const button = {}, note = {}, pause = {};
  const nodes = { '#try-me': button, '#call-note': note, '#solo': { clientWidth: 264 } };
  const sound = { setAttribute(key, value) { this[key] = String(value); } };
  const picker = { elements: ['Ruby','Rusty','Penny'].map(textContent => ({
    parentElement: { querySelector: () => ({ textContent }) },
  })) };
  let bird, cue, active, draws = 0;
  const heard = [];
  class AudioContext {
    resume() {}
    decodeAudioData(index) { return { index, duration: .5 }; }
    createGain() { return { gain: {}, connect() {} }; }
    createBufferSource() {
      return {
        connect: volume => volume,
        start() {
          assert.equal(active, undefined);
          active = this;
          heard.push([bird, this.buffer.index]);
        },
        stop() { active = undefined; },
      };
    }
  }
  const core = {
    launch: () => 0, restart() {}, choose(slot, id) { bird = id; },
    action: () => 13,
    step() { cue = 0; },
    take_cue() { return cue < 8 ? BigInt(cue++) << 32n : -1n; },
  };
  const source = readFileSync(new URL('./calls.js', import.meta.url), 'utf8');
  const calls = runInNewContext(source + `
    const audio = audioPlayer(() => calls.stop());
    const calls = gateCalls(core, audio, () => false);
    calls`, {
    document: { querySelector: key => nodes[key] }, sound, pause, picker, core,
    root: { classList: { contains: () => false, add() {}, remove() {} } },
    devicePixelRatio: 1, reduced: { matches: true }, cancelFrame() {},
    pictures: () => () => { draws++; }, setTimeout() {}, clearTimeout() {},
    window: { AudioContext }, AudioContext, clips: [...Array(8).keys()],
    fetch: path => ({ arrayBuffer: () => parseInt(path) }),
  });
  for (const text of ['Ruby’s cluck','Ruby’s peck','Ruby’s flap','Rusty’s crow','Ruby’s egg pop','Penny’s cheep']) {
    await button.onclick();
    assert.equal(note.textContent, text);
    assert.equal(sound['aria-checked'], 'true');
    assert.equal(pause.title, 'Pause');
  }
  assert.deepEqual(heard, [[0,0],[0,1],[0,3],[1,4],[0,7],[2,5]]);
  assert.equal(draws, 6); // One still per press under reduced motion.
  sound.onclick();
  assert.equal(sound['aria-checked'], 'false');
  assert.ok(!active && !calls.active);
  await Promise.all(Array.from({ length: 8 }, () => button.onclick()));
  assert.equal(sound['aria-checked'], 'true');
  assert.equal(heard.length, 7);
  assert.equal(note.textContent, 'Ruby’s peck');
  const pending = button.onclick();
  calls.stop(); // Pause before the async resume completes.
  await pending;
  assert.equal(pause.title, 'Play');
  assert.ok(!active && !calls.active);
  assert.equal(heard.length, 7);
  for (const [id, label] of [[1,'Rusty’s crow'],[2,'Penny’s cheep']]) {
    calls.choose(id);
    await button.onclick();
    assert.equal(note.textContent, label);
    assert.equal(heard.at(-1)[0], id);
    calls.stop();
    assert.ok(!active);
  }
});

test('subtitles follow the film clock, keep line breaks and survive missing word timings', async () => {
  const track = { dataset: { src: 'demo.vtt' }, track: { cues: [
    { id: '1', startTime: 0, endTime: 2, text: 'This is\nFloxxy.' },
    { id: '2', startTime: 2, endTime: 4, text: 'A chicken.' },
  ] } };
  const words = ['This', 'is', 'Floxxy.'].map((text, i) =>
    ({ text, start: i / 2, end: i / 2 + .3, cue: 0 }));
  const video = { querySelector: () => track, paused: true, currentTime: .2 };
  const line = {
    classList: { toggle(key, value) { this[key] = value; } },
    replaceChildren() { this.parts = []; this.textContent = ''; },
    append(node) { this.parts.push(node); this.textContent += node.textContent ?? node; },
    spoken() { return this.parts.find(node => node.classList?.has('spoken'))?.textContent; },
  };
  const strip = { firstElementChild: line, dataset: {} };
  const frames = new Set();
  const document = {
    querySelector: () => ({ textContent: JSON.stringify(words) }),
    createElement() {
      const classList = new Set();
      classList.remove = classList.delete;
      return { classList };
    },
  };
  const subtitles = runInNewContext(readFileSync(new URL('demo.js', import.meta.url), 'utf8') + '\nsubtitles', {
    document,
    fetch: async () => { throw Error('missing word timings'); },
    nextFrame(fn) { frames.add(fn); return fn; },
    cancelFrame: fn => frames.delete(fn),
  });
  const captions = subtitles(video, strip);
  await captions.load();
  track.onload();
  assert.equal(line.textContent, 'This is\nFloxxy.');
  assert.equal(line.spoken(), 'This');
  video.paused = false;
  video.currentTime = .42;
  captions.refresh();
  assert.equal(line.spoken(), 'This');
  video.currentTime = .5;
  captions.refresh();
  assert.equal(line.spoken(), 'is');
  assert.equal(frames.size, 1);
  video.currentTime = 1.95; // A contiguous line should never flash.
  captions.refresh();
  assert.equal(line.classList.fading, false);
  video.currentTime = 3.95;
  captions.refresh();
  assert.equal(line.classList.fading, true);
  video.paused = true;
  captions.refresh();
  assert.equal(line.classList.fading, false);
  video.paused = false;
  document.hidden = true;
  captions.refresh();
  assert.equal(frames.size, 0);
  document.hidden = false;
  video.paused = true;
  for (const [time, text] of [[1.75, 'This is\nFloxxy.'], [2, 'A chicken.'], [4, '']]) {
    video.currentTime = time;
    captions.refresh();
    assert.equal(line.textContent, text);
    assert.equal(line.spoken(), undefined);
    assert.equal(frames.size, 0);
  }
  video.currentTime = 0;
  captions.refresh();
  assert.equal(line.spoken(), 'This');
  strip.dataset.words = 'demo.words.json';
  await subtitles(video, strip).load();
  track.onload();
  assert.equal(line.textContent, 'This is\nFloxxy.');
  assert.equal(line.spoken(), undefined);
});
