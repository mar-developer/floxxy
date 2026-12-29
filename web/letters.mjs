// Six cutouts on the fence. The egg doubles as the O.
const cuts = {
  F: 'M8 9Q8 3 16 3H93Q99 3 99 10V32Q99 38 92 38H50V50H82Q88 50 88 56V75Q88 81 81 81H50V114Q50 120 43 120H15Q8 120 8 113Z',
  L: 'M7 10Q7 3 14 3H43Q50 3 50 10V82H93Q99 82 99 89V113Q99 120 92 120H14Q7 120 7 113Z',
  O: 'M54 0C83 0 107 48 107 73C107 103 85 122 54 122C22 122 1 103 1 73C1 47 26 0 54 0Z',
  X: 'M7 3H39Q46 3 48 10L56 33L67 9Q69 3 75 3H102Q111 3 106 13L79 59L108 110Q113 120 103 120H71Q64 120 62 114L52 87L41 114Q39 120 32 120H5Q-4 120 1 110L30 61L2 13Q-3 3 7 3Z',
  Y: 'M6 3H36Q43 3 45 10L54 40L65 10Q67 3 74 3H103Q112 3 107 13L76 77V113Q76 120 69 120H40Q33 120 33 113V77L1 13Q-4 3 6 3Z',
};
export function letters() {
  return [...'FLOXXY'].map((letter, i) => `
    <button class="block" disabled aria-label="Throw ${letter}${i === 3 ? ' on the left' : i === 4 ? ' on the right' : ''}">
      <svg viewBox="0 0 110 134" aria-hidden="true">
        <defs><path id="cut${i}" d="${cuts[letter]}"/></defs>
        <g fill="var(--navy)"><use href="#cut${i}" y="12"/><use href="#cut${i}" y="6"/></g>
        <use href="#cut${i}" fill="${i === 2 ? 'white' : 'var(--orange)'}"/>
        ${i === 2 ? '<circle cx="54" cy="71" r="24" fill="var(--orange)"/>' : ''}
      </svg>
    </button>`).join('');
}

export const landscape = `
  <button id="corn" disabled>
    <span>Tap the corn. She’ll peck it.</span>
    <svg viewBox="0 0 140 64" aria-hidden="true">
      ${Array.from({ length: 19 },(_,i)=>`<g transform="translate(${6+i*53%130} ${12+i*31%44})rotate(${i*39})">
        <rect rx="4" width="10" height="13" fill="#b16c22"/>
        <rect y="-3" rx="4" width="10" height="12" fill="#ffb617"/>
        <circle cx="3" r="2" fill="#ffea71"/>
      </g>`).join('')}
    </svg>
  </button>`;
