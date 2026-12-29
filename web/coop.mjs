import { farmPieces } from './art.mjs';

// Use the barn's projection. The two doors face the middle of the yard.
export function house(platform, bird) {
  const { box, poly, wood, repeat } = farmPieces();
  const mac = platform === 'Mac';
  const trim = ['#fffef1','#fff4d6','#ebcd94'];
  const siding = mac ? ['#fff3c8','#ffe7ac','#e0aa68'] : ['#ff9365','#d94731','#a72d22'];
  const batten = mac ? ['#fce8ae','#e7bd7a','#c18b52'] : ['#ef704e','#b73524','#912e1f'];
  const tiles = mac ? ['#497797','#5385a6','#45708d','#517d9a'] : ['#844732','#9c5639','#8b4e36','#995339'];
  const edge = mac ? '#2b4355' : '#552b21';
  const accent = mac ? ['#90bdba','#488b87','#276768'] : ['#ffcf5b','#ef9f30','#ab6224'];
  const shadow = '<ellipse rx="189" ry="80" opacity=".06"/><ellipse rx="175" ry="73" opacity=".08"/>';
  // A timber sill on four feet, then individually dressed boards.
  const legs = [-108,90].map(x => [-85,67].map(y => box(wood,x,y,0,18,18,55)).join('')).join('');
  let wall = box(wood,-119,-95,43,238,190,15)
    + box(siding,-113,-88,58,226,176,138)
    + poly(siding[1],[-113,88,196],[0,88,298],[113,88,196])
    + repeat(13,i=>{
      const x = -108+i*18;
      return box(batten,x,88,58,2,2,134+(108-Math.abs(x))*.9);
    })
    + repeat(10,i=>box(batten,113,-82+i*18,58,2,3,138))
    + box(trim,-114,90,54,11,6,144)+box(trim,103,90,54,11,6,144)
    + box(trim,114,82,54,5,14,144)+box(trim,114,-89,54,5,10,144)
    + box(trim,-118,90,51,236,8,8)+box(trim,114,-92,51,7,188,8);
  // A deep doorway with a lintel and a little vent under the ridge.
  wall += box(trim,-66,91,58,132,8,122)
    + box(accent,-58,99,58,116,6,115)
    + poly('#422922',[-51,106,58],[51,106,58],[51,106,166],[-51,106,166])
    + poly('#291f20',[-51,107,166],[51,107,166],[51,107,58],[37,107,58],[37,107,153],[-51,107,153])
    + box(trim,-70,92,179,140,13,7)
    + repeat(3,i=>box([edge,edge,edge],-29+5*i,91,205+11*i,58-10*i,4,5));

  // Window on the sunny side. One sill carries a flower box, the other
  // a lift-top nest with an egg in the open compartment.
  wall += box(trim,116,-51,97,9,102,75)
    + box(['#4c3228','#422e24','#402a22'],125,-44,104,3,88,61)
    + repeat(4,i=>box(['#ffdf86','#ffe5a2',i%2 ? '#ffd875' : '#ffbd58'],128,-40+(i%2)*43,108+30*Math.floor(i/2),1,37,25))
    + box(trim,129,-3,102,4,6,66)+box(trim,129,-44,131,4,88,5);
  if (mac) {
    wall += box(accent,117,-60,75,44,120,26)+box(trim,115,-63,99,49,126,6)
      + box(wood,122,-57,105,37,114,1);
    for (let i=0; i<7; i++) {
      const x=141, y=-49+i*16, z=120+(i%3)*6;
      wall += poly('#3e743c',[x,y,103],[x+9,y-11,z],[x+3,y,115],[x,y+12,z-4])
        + repeat(5,j=>{
          const angle=j*2*Math.PI/5;
          return detail(x,y,z,5*Math.cos(angle),5*Math.sin(angle),4,i%2 ? '#fff8dd' : '#fe7851');
        })+detail(x,y,z,0,0,3,'#ffb42e');
    }
  } else {
    wall += box(wood,116,-55,59,58,110,34)+box(trim,118,-54,82,57,6,22)
      +box(trim,118,48,82,57,6,22)+box(wood,119,-1,80,55,5,24)
      +poly('#533326',[174,5,71],[174,44,71],[174,44,98],[174,5,98])
      +detail(175,25,79,0,0,7,'#ffefd6',10)
      +poly(edge,[115,-64,119],[115,64,119],[184,64,100],[184,-64,100])
      +box(wood,179,-64,95,7,128,6);
  }
  function detail(x,y,z,dx,dy,r,fill,ry=r) {
    return `<ellipse cx="${((x-y)*.866+dx).toFixed(1)}" cy="${((x+y)*.48-z+dy).toFixed(1)}" rx="${r}" ry="${ry}" fill="${fill}"/>`;
  }

  // Stagger the joints between shingle courses and cap both eaves.
  const rise = x => 311 - Math.abs(x)*.93;
  const roofPoint = (x,y) => [x,y,rise(x)];
  let roof = poly(edge,roofPoint(-135,-110),roofPoint(0,-110),roofPoint(0,111),roofPoint(-135,111))
    + poly(edge,roofPoint(0,-110),roofPoint(135,-110),roofPoint(135,111),roofPoint(0,111));
  for (let row=0; row<6; row++) {
    const x=row*22.5;
    for (let k=0; k<7; k++) {
      const y=-110+k*37-(row%2)*18;
      const a=Math.max(-110,y), b=Math.min(111,y+36);
      if (a>=b) continue;
      roof += poly(tiles[(row*3+k*7)%4],roofPoint(x,a),roofPoint(x,b),roofPoint(x+21,b),roofPoint(x+21,a));
    }
  }
  roof += box([edge,edge,edge],130,-110,175,6,222,12)
    + box(trim,123,-110,167,7,220,10)
    + box([tiles[1],tiles[0],edge],-6,-112,306,12,225,8);
  for (const end of [-135,135]) {
    roof += poly(edge,[0,112,312],[end,112,rise(end)],[end,112,rise(end)-15],[0,112,297])
      +poly(trim[1],[0,113,307],[end,113,rise(end)-5],[end,113,rise(end)-13],[0,113,299]);
  }
  const ramp = poly(wood[2],[-47,107,48],[47,107,48],[47,229,0],[-47,229,0])
    +poly(wood[2],[47,107,48],[47,107,58],[47,229,8],[47,229,0])
    +poly('#d59151',[-47,107,58],[47,107,58],[47,229,8],[-47,229,8])
    +repeat(5,i=>box(wood,-47,114+24*i,52-9.8*i,94,8,6))
    +box(wood,-57,98,48,114,14,11);

  return `<svg class="house" viewBox="-254 -376 508 516" aria-hidden="true" focusable="false">
    <g transform="scale(${mac ? -1 : 1} 1)">
      ${shadow}${legs}${wall}${roof}${ramp}
      <g class="tenant"><image href="${bird.image}" x="-10" y="-155" width="202" height="202" transform="scale(-1 1)"/></g>
    </g>
  </svg>`;
}

// Knots and nail heads stay at the ends as the lettering gets wider.
const board = `<svg class="timber" viewBox="0 0 300 150" preserveAspectRatio="none" aria-hidden="true">
  <path fill="#855030" d="M47 130h18v38H47zM234 130h18v38h-18z"/>
  <path fill="#b8753e" d="M47 130h13v38H47zM234 130h13v38h-13z"/>
  <path fill="#714028" d="M0 11L5 4H295L300 9V142L295 149H7L0 142Z"/>
  <path fill="#d49350" d="M0 6L5 0H295L300 5V135L295 141H6L0 134Z"/>
  <path fill="#ffdf9f" d="M0 5L6 0H294L300 6V62L289 66L300 67V132L294 137H5L0 132V86L14 83L0 82Z"/>
  <path fill="#f2bd78" d="M0 6L6 0H294L300 6L206 4H68ZM0 123Q34 126 48 120L20 127L0 126ZM300 98Q272 95 250 98L277 93H300ZM0 42L47 39L28 42ZM300 29L255 31L300 25Z"/>
  <g fill="#885433">
    <circle cx="14" cy="14" r="4"/><circle cx="286" cy="14" r="4"/><circle cx="14" cy="121" r="4"/><circle cx="286" cy="121" r="4"/>
  </g>
</svg>`;

export function download(release, platform, repo) {
  const { released, local, tag, file, bytes, version = '0.1.0' } = release[platform];
  const type = platform === 'Mac' ? '.dmg' : '.exe';
  const system = platform === 'Mac' ? 'macOS 14 or newer' : 'Windows 10 or 11';
  let action = 'Coming soon';
  // Keep the pending sign in keyboard order. It has no action or URL.
  let start = '<button class="download" type="button" aria-disabled="true">';
  if (released) {
    if ((!local && !tag) || !file?.toLowerCase().endsWith(type) || !Number.isSafeInteger(bytes) || bytes <= 0) throw Error('Incomplete download configuration for ' + platform);
    const url = local ? 'download/' + encodeURIComponent(file)
      : repo + '/releases/download/' + [tag,file].map(encodeURIComponent).join('/');
    const size = bytes >= 1e6 ? (bytes / 1e6).toFixed(1) + ' MB' : Math.ceil(bytes / 1000) + ' KB';
    start = `<a class="download" href="${url}"${local ? ' download' : ''} aria-describedby="open-${platform}">`;
    action = `↓ Download <small>${type} · ${size} · v${version}</small>`;
  }
  return `${start}${board}<strong>${platform}</strong><span>${action}</span><small>${system}</small>${released ? '</a>' : '</button>'}`;
}
