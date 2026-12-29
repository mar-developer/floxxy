// The page's own moving moments, apart from the walk. Each plays once when
// it is seen and then stays still.

// The walk's night goes on here, with the same dots for stars. They come out
// one after another, at uneven times, and then stay as they are.
function heavens(paused) {
  // Across and down in percent, size, and seconds into the scene.
  const STARS = [
    [22, 19, 4, .5], [83, 33, 3, 1.3], [8, 34, 3, 1.7], [91, 23, 5, 3.1], [33, 8, 3, 3.5], [68, 6, 4, 5.2],
    [96, 45, 3, 6], [4, 9, 4, 6.3], [17, 52, 4, 8.4], [84, 56, 4, 9.1], [27, 36, 3, 11.3], [88, 38, 3, 11.8],
    [6, 64, 3, 14.6], [74, 17, 3, 16.2],
  ];
  const sky = document.createElement('div');
  sky.className = 'heavens';
  sky.setAttribute('aria-hidden', 'true');
  sky.innerHTML = `<svg class="moon" viewBox="0 0 100 100"><path d="M60 2A49 49 0 1 0 98 60 40 40 0 0 1 60 2z"/></svg>
    <svg class="dots">${STARS.map(([x, y]) => `<circle cx="${x}%" cy="${y}%"/>`).join('')}</svg>`;
  document.querySelector('#night').prepend(sky);
  const dots = [...sky.querySelectorAll('circle')];
  function size() {
    const unit = walk.unit || Math.min(1, .5 + innerWidth / 2400);
    sky.style.setProperty('--u', unit + 'px');
    dots.forEach((dot, i) => dot.setAttribute('r', STARS[i][2] * unit));
  }
  size();
  walk.onlayout(size);
  const trail = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  trail.setAttribute('viewBox','0 0 240 240');
  trail.classList.add('dipper');
  // The little chick is written in stars at the sound of the first cheep.
  const stars = [[32,114],[66,126],[97,115],[108,66],[139,47],[170,57],[184,79],[214,96],[182,108],[171,152],[142,175],[90,173],[49,150],[32,114]];
  trail.innerHTML = `<polyline points="${stars.join(' ')}" fill="none" stroke="var(--sky)" stroke-width="2" pathLength="1"/>
    ${stars.map(([x,y]) => `<circle cx="${x}" cy="${y}" r="5"/>`).join('')}
    <circle cx="150" cy="80" r="7" fill="var(--orange)"/>`;
  sky.append(trail);
  let rising = [];
  function hide() {
    trail.style.display = "none";
    for (const star of rising) star.cancel();
    rising = dots.map((dot, i) => {
      const star = dot.animate([{ opacity: 0, transform: 'scale(.2)' }, { opacity: 1, transform: 'none' }],
        { delay: STARS[i][3] * 1000, duration: 320, easing: 'cubic-bezier(.2,.8,.3,1)', fill: 'backwards' });
      star.pause();
      return star;
    });
  }
  if (!paused) hide();
  return {
    hide,
    hatch() {
      if (!trail.style.display) return;
      trail.style.display = '';
      rising.push(trail.firstElementChild.animate([
        { strokeDasharray: '1', strokeDashoffset: '1' },
        { strokeDasharray: '1', strokeDashoffset: '0' },
      ], 1700));
    },
    run(on) {
      for (const star of rising) {
        if (star.playState === 'finished') continue;
        if (on) star.play();
        else star.pause();
      }
    },
  };
}
