// The four toys share one patch of ground. Their silhouettes double as targets.
const sock = `<path fill="var(--orange)" d="M36 2h28v60l24 13q18 21-11 24L36 80z"/><path fill="white" d="M36 10h28v6H36zM36 21h28v6H36zM83 72q-18 2-15 23l10 4q32-4 5-27"/>`;
const shirt = `<path fill="white" d="M31 4Q50 19 69 4L99 22L83 47L75 42V95H25V42L17 47L1 22Z"/>
  <path fill="var(--orange)" d="M50 35C40 35 33 54 33 61a17 17 0 0 0 34 0C67 54 60 35 50 35"/>`;
const pants = `<path fill="#6695bf" d="M18 4h64l10 80H58L50 48 42 84H8Z"/><path fill="#82503a" d="M17 12h66v6H17zM16 22h21v10q-12 12-21 0z"/>`;
const peg = '<rect x="44" y="-5" width="9" height="20" rx="2" fill="var(--orange)"/>';
export function tryHer() {
  return `<section id="try" aria-labelledby="try-title">
    <h2 id="try-title">Play in the garden</h2>
    <p class="resting">She pecks on a click, scratches when you scroll and hangs on when you drag.</p>
    <p id="discovery" class="sr" role="status"></p>
    <button id="line" disabled aria-label="Drag the shirt and she hangs on">
      <svg class="rope" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><path d="M0 0Q50 60 100 0" stroke="white" fill="none" stroke-width="5" vector-effect="non-scaling-stroke"/></svg>
      ${[sock,pants,shirt,sock,sock].map(item => `<svg class="washing${item === shirt ? ' shirt' : ''}" aria-hidden="true" viewBox="0 0 100 105">${item}${peg}</svg>`).join('')}
      <span>Drag the shirt.<br>She’ll hang on.</span>
    </button>
    <button id="sack" disabled aria-label="Tap the bag and watch the flock peck">
      <svg viewBox="0 0 160 190" aria-hidden="true">
        <path fill="var(--orange)" d="M16 13Q35 -11 69 10Q86 23 143 3L121 48C159 96 161 161 145 175Q101 194 14 176Q-7 138 36 47Z"/>
        <path fill="var(--navy)" d="M32 35Q55 42 125 34L128 48Q75 55 30 47Z"/>
        <path fill="white" d="M23 69Q71 84 135 70L150 133Q85 146 8 132Z"/>
        <path fill="#82503a" d="M81 134Q52 125 47 90Q79 99 81 120Q88 91 117 90Q104 130 81 134Z"/>
        <path fill="var(--orange)" d="M80 117Q56 90 80 74Q104 88 80 117"/>
      </svg><span>Tap the bag.<br>Watch them peck.</span>
    </button>
    <button id="pinwheel" disabled aria-label="Shake your pointer or tap the pinwheel to ruffle her feathers">
      <svg viewBox="0 0 200 200" aria-hidden="true"><g>
        ${[0,90,180,270].map(angle => `<g transform="rotate(${angle} 100 100)">
          <path fill="var(--orange)" d="M100 100L30 30H105Q146 38 100 100"/>
          <path fill="white" d="M100 100Q76 54 106 30Q142 39 100 100"/>
        </g>`).join('')}
        <circle cx="100" cy="100" r="14" fill="var(--navy)"/>
      </g></svg><span><b class="desktop">Shake your pointer.</b><b class="phone">Tap the pinwheel.</b><br>Her feathers fly.</span>
    </button>
    <button id="dig" disabled aria-label="Scroll to make her scratch, or tap to find the worm">
      <svg viewBox="0 0 230 155" aria-hidden="true">
        <g class="worm" fill="var(--navy)">
          <path d="M107 129C72 68 163 98 126 33" fill="none" stroke="var(--orange)" stroke-width="30" stroke-linecap="round"/>
          <circle cx="119" cy="29" r="3"/><circle cx="130" cy="28" r="3"/>
          <path fill="var(--navy)" d="M99 21l50-9 1 6-50 8zM109 21L105 4l25-4 3 18Z"/>
        </g>
        <path fill="#82503a" d="M0 140Q7 115 38 109Q61 46 111 88Q163 54 184 108Q214 101 230 141Q127 163 0 140"/>
        <path fill="#6695bf" d="M23 133q10-22 30-5zM143 107q0-15 23-2zM172 131q8-17 24-3z"/>
      </svg><span><b class="desktop">Scroll to make her<br>scratch for worms.</b><b class="phone">Tap the soil.<br>She’ll scratch.</b></span>
    </button>
    <div class="scramble" aria-hidden="true"><div class="scene"></div><div class="scene"></div></div>
    <div class="scatter" aria-hidden="true"></div>
    <a class="next-stop" href="#barn">To the barn →</a>
  </section>`;
}

export const barn = `<section id="barn" aria-label="The barn">
  <noscript><svg class="static-barn" viewBox="-214 -382 428 490" aria-hidden="true"><use href="#still-barn"/></svg></noscript>
  <button id="knock" disabled aria-label="Tap the door four times fast to make her jump">
    <span>Tap the door four times fast.<br>She’ll jump!</span>
  </button>
  <button id="butterfly" disabled aria-label="Tap the butterfly to see her chase it">
    <svg viewBox="0 0 128 100" aria-hidden="true">
      <path fill="var(--orange)" d="M64 59Q14 -28 5 16Q-2 51 28 59Q-10 100 61 84L64 61Q115 -31 123 17Q130 51 99 59Q138 100 67 84Z"/>
      <path fill="var(--navy)" d="M63 42Q47 11 44 22L59 48Q54 93 64 98Q74 93 69 48L84 22Q81 11 63 42Z"/>
      <circle cx="27" cy="31" r="11" fill="white"/><circle cx="101" cy="31" r="11" fill="white"/>
    </svg>
    <span>Tap the butterfly.<br>Watch her chase it.</span>
  </button>
  <a href="#flock">Meet the flock →</a>
</section>`;
