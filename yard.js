function farmPieces() {
  const point = ([x,y,z=0]) => [Math.round((x-y)*8.66)/10,Math.round(((x+y)*.48-z)*10)/10];
  const poly = (fill,...vertices) => '<polygon fill="'+fill+'" points="'+vertices.map(point).join(' ')+'"/>';
  const group = (x,y,art,scale=1) => `<g transform="translate(${x} ${y}) scale(${scale})">${art}</g>`;
  const ring = (x,y,r,c,ry=r) => `<ellipse cx="${x}" cy="${y}" rx="${r}" ry="${ry}" fill="${c}"/>`;
  const shade = (w,h) => `<ellipse rx="${w}" ry="${h}" opacity=".12"/>`;
  const repeat = (n,fn) => Array.from({length:n},(_,i)=>fn(i)).join('');
  const snow = ['#fffef1','#f9f0d6','#d8c6a3'];
  const wood = ['#ecae67','#bc713d','#904723'];
  const red = ['#fa7b58','#d94b35','#ae3827'];
  const straw = ['#ffe67f','#f3b535','#d88f22'];
  const slate = ['#506071','#414c5c','#263849'];
  function box([a,b,c],x,y,z,w,d,h) {
    const X=x+w,Y=y+d,Z=z+h;
    return poly(b,[x,Y,z],[X,Y,z],[X,Y,Z],[x,Y,Z])
      +poly(c,[X,Y,z],[X,y,z],[X,y,Z],[X,Y,Z])
      +poly(a,[x,y,Z],[X,y,Z],[X,Y,Z],[x,Y,Z]);
  }
  function shed() {
    let wall = box(red,-99,-105,0,198,210,143);
    // Battened sides with a row of little shutters.
    for(let y=-100;y<105;y+=18)wall+=box(['#f4704a','#bc3d2c','#b93c28'],98,y,0,4,5,142);
    for(let y=-80;y<95;y+=72) {
      wall += box(snow,102,y,53,5,44,54) + box(slate,107,y+5,58,2,34,44)
        + box(snow,109,y+20,58,2,4,44) + box(snow,109,y+5,78,2,34,4)
        + box(wood,109,y-3,48,11,50,6);
    }
    for(let x=-94;x<96;x+=17)wall+=box(['#ff8457','#e85a3a','#bc3726'],x,105,0,6,3,143);
    wall+=poly(red[1],[-101,106,135],[-67,106,200],[0,106,239],[67,106,200],[101,106,135])
      +box(snow,-100,106,0,8,6,145)+box(snow,94,106,0,8,6,145)
      +box(snow,-101,106,131,203,6,9)+box(snow,99,98,0,6,8,144)
      +box(snow,99,-105,0,6,8,144)+box(snow,100,-105,0,6,210,8)
      +box(snow,-63,109,0,126,4,113)+box(['#ae3526','#ad3727','#8f2c21'],-56,113,0,112,4,105);
    wall+=poly('#442e2a',[-56,117,0],[56,117,0],[56,117,105],[-56,117,105])+'<g class="panes">';
    wall+=poly('#bd3828',[-56,117,0],[56,117,0],[56,117,105],[-56,117,105]);
    for(let x=-56;x<55;x+=56) {
      wall+=poly(snow[1],[x,118,0],[x+7,118,0],[x+56,118,95],[x+56,118,105],[x+49,118,105],[x,118,10])
        +poly(snow[1],[x,118,105],[x+7,118,105],[x+56,118,10],[x+56,118,0],[x+49,118,0],[x,118,95]);
    }
    wall+=box(snow,-3,117,0,6,4,106)+'</g>'+box(snow,-26,108,157,52,6,43)+box(slate,-20,114,163,40,4,31)
      +box(snow,-2,118,163,4,2,31)+box(snow,-20,118,177,40,2,4);
    const ridge=[[-116,137],[-72,207],[0,250],[72,207],[116,137]];
    for(let i=0;i<4;i++) {
      const [x,z]=ridge[i],[X,Z]=ridge[i+1];
      const plane=(color,back,front)=>poly(color,[x,back,z],[X,back,Z],[X,front,Z],[x,front,z]);
      wall+=plane(['#99402a','#ef5c42','#fd7651','#dc4834'][i],-120,122);
      for(let y=-108;y<120;y+=21)wall+=plane(i==2?'#ff9267':'#ed5a43',y,y+3);
      wall+=poly('#fff7db',[x,122,z],[X,122,Z],[X,122,Z-11],[x,122,z-11]);
    }
    // Vent on the ridge with a standing seam cap.
    wall+=box(snow,-25,-53,231,50,50,56);
    for(let z=253;z<277;z+=7)wall+=box(slate,-17,-3,z,34,2,4)+box(slate,25,-45,z,2,34,4);
    wall+=poly('#d0462b',[-36,8,285],[36,8,285],[0,-28,319])
      +poly('#9e3626',[36,8,285],[36,-64,285],[0,-28,319])
      +box(wood,-2,-30,316,4,4,30)
      +poly('#ffbd35',[0,-28,346],[36,-28,338],[0,-28,328]);
    return shade(182,85)+wall;
  }
  function orchard() {
    let art=shade(56,22)+box(wood,-9,-9,0,18,18,85);
    for(const [x,y,r] of [[-26,-78,41],[31,-78,39],[2,-113,52],[-8,-67,36]]){
      art+=ring(x,y,r,'#388054')+ring(x-3,y-7,r*.93,'#57a64d')+ring(x-11,y-13,r*.71,'#82bf4c');
    }
    for(const [x,y] of [[-42,-84],[-18,-132],[28,-112],[50,-75],[2,-75],[-22,-49]])art+=ring(x,y,8,'#bd3825')+ring(x-2,y-3,6,'#fc6440')+ring(x-5,y-5,2,'#ffd393');
    return art;
  }
  function hay(x,y,z=0) {
    return box(straw,x,y,z,82,56,49)+[16,61].map(i=>poly('#c28e32',[x+i,y,z+50],[x+i+5,y,z+50],[x+i+5,y+56,z+50],[x+i,y+56,z+50])+poly('#a56924',[x+i,y+56,z],[x+i+5,y+56,z],[x+i+5,y+56,z+50],[x+i,y+56,z+50])).join('');
  }
  function crop() {
    let art=box(['#a9613f','#8b4d2f','#754129'],-106,-62,0,212,124,12);
    for(let i=0;i<3;i++)for(let j=0;j<6;j++) {
      const [x,y]=point([-88+j*35,-44+i*41,12]);
      art+=group(x,y,shade(16,7)+ring(0,0,9,'#f88d2b',6)+
        '<path fill="#3d8647" d="M0 0Q-22 -1 -13 -19Q-1 -16 0 -4Q3 -23 16 -20Q19 -8 0 0"/><path fill="#8cce49" d="M0 0Q-10 -26 1 -32Q14 -22 0 0"/>');
    }
    return art;
  }
  function fence(n,flip=false) {
    const plank=(p,x,y,z,w,d,h)=>flip?box(p,y,x,z,d,w,h):box(p,x,y,z,w,d,h);
    return plank(snow,0,0,14,n*62,5,10)+plank(snow,0,0,39,n*62,5,10)
      +repeat(n+1,i=>plank(snow,i*62,-5,0,12,14,62)+plank(snow,i*62-1,-6,60,14,16,5));
  }
  function flowers() {
    return repeat(7,i=>group((i*37)%92,i%3*10,
      '<path fill="#549d44" d="M0 4q-13 1-15-10l14 7 4-16 5 16 12-6Q17 8 0 4"/>'+
      repeat(5,j=>ring(Math.round(Math.sin(j*1.257)*6),-10+Math.round(Math.cos(j*1.257)*6),5,i%2?'#fffdea':'#ffba26'))+ring(0,-10,4,'#d88423'),.55+i%3*.2));
  }
  // The control points lie a third of a span in from each end, so x is
  // linear in t. Use the very same cubic for feet and both banks of sand.
  function curve(points) {
    function edge(list, dy, command) {
      const [x,y] = list[0];
      let d = command + x + ' ' + (y+dy);
      for (let i=1; i<list.length; i++) {
        const [a,b] = list[i-1], [c,dest] = list[i], third = (c-a)/3;
        d += 'C'+[a+third,b+dy,c-third,dest+dy,c,dest+dy].join(' ');
      }
      return d;
    }
    return {
      get bank() { return edge(points,0,'M')+'V900H0Z'; },
      get ribbon() { return edge(points,-halfWidth,'M')+edge([...points].reverse(),halfWidth,'L')+'Z'; },
      at(x) {
        let i=1;
        while (i<points.length-1 && x>points[i][0]) i++;
        const [a,b] = points[i-1], [c,d] = points[i];
        const t = Math.min(1,Math.max(0,(x-a)/(c-a)));
        return b + (d-b)*t*t*(3-2*t);
      },
    };
  }
  const halfWidth = 74;
  function lane(w,dusk) {
    // Leave space below the washing for a high stretch through the garden.
    // Spread the remaining bends across the actual travel of the flock.
    const bends = [[-.62*w,589],[.43*w,666],[1.46*w,787],[2.49*w,555],[3.51*w,663]];
    const count = Math.max(1,Math.round((dusk/w-3.51)/1.21));
    for (let i=1; i<=count; i++) {
      bends.push([3.51*w + (dusk-3.51*w)*i/count, i%2 ? 580 : 618]);
    }
    bends.push([dusk+1.36*w,794],[dusk+2.9*w,711]);
    return curve(bends);
  }
  return { curve, lane, halfWidth, box,poly,group,repeat,wood,red,straw,orchard,crop,flowers,fence,hay,shed };
}
function farmModel() {
  const yard = document.querySelector('.yard');
  const { curve,lane:road,halfWidth,box,poly,group,repeat,wood,red,straw,orchard,crop,flowers,fence,hay,shed } = farmPieces();
  function paint(stage, x, y, size, picture, name='') {
    const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
    svg.setAttribute('aria-hidden','true');
    svg.setAttribute('width','2'); svg.setAttribute('height','2');
    svg.classList.add('model');
    if(name)svg.classList.add(name);
    svg.style.left=x+'%'; svg.style.top=y+'%';
    svg.style.zIndex=Math.round(y*10);
    svg.style.setProperty('--size',size);
    svg.innerHTML=picture;
    stage.prepend(svg);
    return svg;
  }
  const svg = () => {
    const field = document.createElementNS('http://www.w3.org/2000/svg','svg');
    field.setAttribute('aria-hidden','true');
    field.setAttribute('preserveAspectRatio','none');
    return field;
  };
  const terrain = svg();
  terrain.classList.add('terrain');
  document.querySelector('.lens').prepend(terrain);
  const demo = document.querySelector('#demo');
  const garden = document.querySelector('#try');
  const barn = document.querySelector('#barn');
  const night = document.querySelector('#night');
  const get = document.querySelector('#get');
  const stops = [yard,demo,garden,barn,night,get];
  // The longer flock strip goes between the last day stop and Night.
  const flockIndex = stops.indexOf(night);
  // Vertical reading mode uses individual views of the same field.
  const lawns = stops.map(stage => {
    const field = svg();
    field.classList.add('lawn');
    stage.prepend(field);
    return field;
  });
  let lane, scale, offset = 0;
  // The lane at the coops has room below the boards for the whole family.
  function atCoops(x,ground,y) {
    if (ground) return ground === get;
    const field = origins.get(get);
    return lane ? (offset+x)*scale >= field.start : y+scrollY >= field.top;
  }
  // Keep the visiting family below the desktop controls on short screens.
  function passing(x,ground,y) {
    if (atCoops(x,ground,y)) return true;
    if (ground) return ground === demo;
    const field = origins.get(demo);
    const place = (offset+x)*scale;
    return lane ? place >= field.start && place < origins.get(garden).start
      : y+scrollY >= field.top && y+scrollY < field.top+field.height;
  }
  const scenery = [], origins = new Map();
  function pan(x) {
    offset = x;
    terrain.style.transform = 'translate3d('+(-x)+'px,0,0)';
  }
  function constrain(center,y,reach) {
    return Math.min(center+reach,Math.max(center-reach,y));
  }
  // Roaming pairs use local field coordinates. The visiting family uses
  // camera coordinates, with one footfall per independently drawn bird.
  function feet(x,y,margin=0,ground) {
    let origin = ground && origins.get(ground);
    if (lane) {
      const start = origin ? origin.start : offset*scale;
      const top = origin ? origin.top : 0;
      const center = lane.at(start+x*scale)/scale-top;
      if (atCoops(x,ground)) return constrain((scale>1.45 ? 767 : 785)/scale,y,8/scale);
      return constrain(center,y,Math.max(0,halfWidth/scale-margin));
    }
    // Short windows and reduced motion stack the fields vertically.
    const pageY = y+scrollY;
    if (!ground) {
      for (const field of origins.values()) {
        if (field.top<=pageY && field.top+field.height>pageY) origin = field;
      }
    }
    if (!origin) return y; // The plain picker grid has no sand.
    const center = origin.path.at(x*1440/origin.width)*origin.height/900;
    const top = ground ? 0 : origin.top-scrollY;
    if (origin === origins.get(get)) return constrain(top+origin.height*.853,y,origin.height*.016);
    return constrain(center+top,y,Math.max(0,halfWidth*origin.height/900-margin));
  }
  function landscape(width,height,travel,unit,shift) {
    scale = 900 / height;
    const w = width*scale, total = w*(stops.length+1) + travel*scale, dusk = total-2*w;
    terrain.style.width = ((stops.length+1)*width + travel) + 'px';
    terrain.setAttribute('viewBox', '0 0 ' + total + ' 900');
    const colors = [flockIndex*w+travel*scale*.43,dusk-w*.77,dusk-w*.09,dusk+w*.57,dusk+w*.7,dusk+w*.94,dusk+w*1.09];
    function light(name,day,gold,dark,twilight,dawn) {
      // Ease into daylight just before the coops. Keep the warm sunset
      // on the way into Night, away from the blue morning sky.
      return `<linearGradient gradientUnits="userSpaceOnUse" id="field-${name}" x1="0" x2="${total}">
        ${[day,gold,dark,dark,twilight,dawn,day].map((color,i)=>`<stop offset="${colors[i]/total}" stop-color="${color}"/>`).join('')}
      </linearGradient>`;
    }
    lane = road(w,dusk);
    const hills = (name,base,depth,phase,span) => {
      const count = Math.ceil(total/span)+3;
      const points = Array.from({length:count},(_,i)=>{
        const x = (i-phase+.12*Math.sin(3.6*i+phase))*span;
        // On portrait screens the second house is nearer the viewer.
        // Lift the meadow behind the first house to meet its ramp.
        const rise = width<=height*.75 && name!=='near' ? 107*Math.min(1,Math.max(0,(x-dusk)/w)) : 0;
        return [x,base-rise+depth*((i%2 ? -1 : 1)+.34*Math.sin(i*2.21+phase))];
      });
      return `<path fill="url(#field-${name})" d="${curve(points).bank}"/>`;
    };
    const grit = repeat(Math.floor(total/9), i => {
      const x = i*467%total, y = 485+(i*i*37)%413;
      return 'M'+Math.round(x)+' '+y+'l-9-4 9-4 9 4z';
    });
    terrain.innerHTML = `<defs>
      ${light('sky','#bde8fb','#ffcb96','#1a2d48','#354e6c','#a7d3eb')}
      ${light('far','#b6da77','#c0ae60','#243b4b','#3d5753','#a0c779')}
      ${light('meadow','#a4ce64','#9f9849','#2c4744','#425f4c','#93bd68')}
      ${light('near','#95c257','#82874d','#233b3b','#385342','#85b05b')}
      ${light('lane','#f5d698','#d5aa6a','#39514e','#5a695b','#dec693')}
    </defs>
    <rect width="100%" height="100%" fill="url(#field-sky)"/>
    ${hills('far',350,43,1.21,Math.max(445,w*.43))}
    ${hills('meadow',436,33,.68,Math.max(520,w*.59))}
    ${hills('near',817,32,1.4,Math.max(630,w*.73))}
    <path fill="url(#field-lane)" d="${lane.ribbon}"/>
    <path opacity=".07" d="${grit}"/>`;
    const world = x => flockIndex*w + (x-shift)*unit*scale;
    const perch = yard.querySelector('.perch');
    const header = height-yard.clientHeight;
    perch.style.top = (lane.at(w*.44)/scale-header)+'px';
    // The first stop starts below the header. Keep the grain on its lane.
    yard.style.setProperty('--grain-y',(lane.at(w*.69)/scale-header)+'px');
    // The strip's origin is at the bottom, also on tall phones.
    stops.forEach((stop,i) => origins.set(stop, {
      start: i<flockIndex ? i*w : dusk+(i-flockIndex)*w, top: i===0 ? header : 0,
    }));
    for (const {x,y,depth,transform} of scenery) {
      const boundary = (lane.at(world(x))-900-halfWidth-35)/(unit*scale)+800;
      transform.setTranslate(x,Math.min(y,boundary-depth));
    }
    return x => (900-lane.at(world(x)))/(unit*scale);
  }
  function vertical() {
    lane = null;
    const palette = ['#b6da77','#a4ce64','#95c257','#f5d698'];
    const bands = [[[0,319],[550,388],[1280,275],[1800,374]],[[0,467],[850,391],[1610,470]],[[0,796],[680,855],[1490,770]]];
    lawns.forEach((field,i) => {
      field.setAttribute('viewBox','0 0 1440 900');
      const shades = stops[i]===night ? ['#243b4b','#2c4744','#233b3b','#39514e'] : palette;
      const y = [655,787,556,660,650,767][i];
      const path = curve([[-580,y-78],[689,y],[1980,y-78]]);
      const rise = stops[i]===get && (innerWidth<560 || innerWidth<=innerHeight*.75) ? -107 : 0;
      const {top,height,width} = field.getBoundingClientRect();
      origins.set(stops[i],{path,top:top+scrollY,height,width});
      field.innerHTML = bands.map((points,j)=>`<path fill="${shades[j]}" d="${curve(points.map(([x,y])=>[x,y+(j===2 ? 0 : rise)])).bank}"/>`).join('')
        +`<path fill="${shades[3]}" d="${path.ribbon}"/>`;
    });
    yard.querySelector('.perch').style.top = '';
    yard.style.removeProperty('--grain-y');
    for (const {x,y,transform} of scenery) transform.setTranslate(x,y);
  }
  const stack = hay(-42,-30)+hay(42,-30)+hay(-6,-28,50);
  paint(yard,14,46,.71,shed(),'redbarn');
  paint(yard,88,44,.98,orchard());
  paint(yard,93,47,.77,flowers());
  paint(yard,78,43,.85,crop());
  paint(yard,27,47,.68,stack);
  paint(yard,74,45,.76,fence(4,true),'yard-fence');
  for (const [x,y] of [[6,52],[36,48],[92,47]]) paint(yard,x,y,.84,flowers());
  paint(yard,48,87,.77,flowers());
  paint(demo,9,49,1.18,orchard());
  paint(demo,12,57,.73,stack);
  paint(demo,5,61,.98,flowers(),'daisies');
  paint(demo,91,48,1,orchard());
  paint(demo,95,54,.76,fence(3,true));
  paint(demo,85,63,.91,flowers(),'daisies');
  paint(garden,5,46,.99,orchard());
  paint(garden,3,52,.68,flowers());
  paint(garden,89,45,.65,crop());
  paint(garden,86,42,.58,fence(2,true));
  paint(garden,97,48,.95,orchard());

  paint(barn,46,50,1.02,shed(),'loft');
  paint(barn,12,49,.94,orchard());
  paint(barn,6,55,.78,flowers());
  paint(barn,21,52,.92,stack);
  paint(barn,4,46,.84,fence(3));
  paint(barn,77,44,.92,fence(4,true));
  paint(barn,84,48,.81,crop());
  paint(barn,71,54,.82,flowers());
  paint(barn,92,44,.95,orchard());
  paint(barn,94,53,.6,flowers());
  paint(get,7,48,.89,orchard());
  paint(get,93,45,.96,orchard());
  paint(night,4,39,.9,fence(4));
  paint(night,95,48,.88,fence(4,true));
  paint(night,15,48,.92,orchard());
  paint(night,83,53,.80,stack);

  const resize = () => {
    const ratio = Math.min(innerWidth/1280, innerHeight/800);
    document.documentElement.style.setProperty('--model', Math.max(.31,ratio));
  };
  new ResizeObserver(resize).observe(yard);
  resize();
  return {
    landscape, vertical, pan, feet, passing,
    walk(ground) {
      const coop = box(wood,-109,-96,0,218,192,96)
        +box(red,-109,-96,65,218,192,112)
        +poly('#ef6549',[-109,96,177],[109,96,177],[0,96,250])
        +poly('#fec860',[-57,98,94],[57,98,94],[57,98,151],[-57,98,151])
        +box(wood,-6,98,94,12,3,57)+box(wood,-57,98,118,114,4,7)
        +poly('#502e22',[110,25,0],[110,-47,0],[110,-47,77],[110,25,77])
        +poly('#a76b45',[110,25,0],[110,-47,0],[210,-47,-25],[210,25,-25])
        +poly('#e25336',[-133,-113,175],[0,-113,266],[0,113,266],[-133,113,175])
        +poly('#85392b',[0,-113,266],[133,-113,175],[133,113,175],[0,113,266])
        +poly('#ffebc4',[-133,113,175],[0,113,266],[133,113,175],[133,113,159],[0,113,250],[-133,113,159]);
      // The last number is the front edge of each footprint, measured
      // below its origin. Keep the field behind the nearest bank.
      function place(x,y,art,size,depth) {
        ground.insertAdjacentHTML('beforeend',group(x,y,art,size));
        const transform = ground.lastElementChild.transform.baseVal.getItem(0);
        scenery.push({x,y,depth,transform});
      }
      place(775,452,orchard(),1.2,29);
      place(940,454,crop(),.72,60);
      place(1390,407,fence(3)+fence(3,true),.86,88);
      place(1890,420,orchard(),1.2,29);
      place(1995,443,stack,.79,59);
      place(2180,414,crop(),.72,60);
      place(2530,415,box(wood,-55,-23,8,110,46,33)+box(straw,-52,-21,42,104,42,4),1,32);
      place(2940,410,fence(4),1,132);
      place(3170,422,orchard(),1.16,29);
      place(3860,408,fence(4),.89,118);
      place(4310,383,coop,.91,130);
    },
  };
}

'use strict';

// One frame loop for the page. It rests when nobody has asked for a frame.
const frames = new Map();
let frameId = 0, looping;
function nextFrame(work) {
  frames.set(++frameId, work);
  looping ||= requestAnimationFrame(now => {
    looping = null;
    const due = [...frames];
    for (const [id, work] of due) {
      if (!frames.delete(id)) continue;
      try { work(now); } catch (error) { reportError(error); }
    }
  });
  return frameId;
}
function cancelFrame(id) { frames.delete(id); }

// The flock's yard. One unit is 1/900 of a full-height desktop stage, and
// every place below is in units, so the whole day scales as one drawing.
const sceneryArt = farmModel();
const walk = (() => {
  const root = document.documentElement;
  const section = document.querySelector('#flock');
  const route = document.querySelector('.route');
  const marker = route.querySelector('.distance');
  const rail = route.querySelector('.rail');
  const panels = [...rail.children];
  const hen = document.querySelector('#chase');
  const controls = document.querySelector('.utilities');
  const flockIndex = panels.indexOf(section);
  const onFarm = () => form === 'held';
  const end = () => W * (panels.length - 1) + travel;
  const stopAt = i => W * i + (i > flockIndex ? travel : 0);
  const stripBox = () => (onFarm() ? marker : section).getBoundingClientRect();
  function pan() {
    if (!onFarm()) return;
    const x = clamp(0, scrollY, end()) - clamp(0, scrollY - flockIndex*W, travel);
    sceneryArt.pan(clamp(0,scrollY,end()));
    rail.style.transform = `translate3d(${-x}px,0,0)`;
    if (hen.parentNode !== rail) rail.append(hen);
    hen.style.setProperty('--pan', x + 'px');
    controls.classList.toggle('along', x >= W*.38);
    controls.style.transform = x >= W*.38 ? `translateX(${x}px)` : '';
  }
  function visit(y) {
    lenis?.reset();
    scrollTo({ top: y, behavior: 'instant' });
    pan();
  }
  const [stage, scroller, track] = ['.view', '.walk', '.track'].map(s => section.querySelector(s));
  const labels = [...section.querySelectorAll('label')];
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  const touch = matchMedia('(pointer: coarse)');
  const clamp = (low, x, high) => Math.max(low, Math.min(high, x));

  const LENGTH = 4800, COOP = 4310;
  // Centre of each bird and how far its feet are from the bottom.
  const SPOTS = [
    [200, 206], [450, 222], [665, 192],
    [1320, 200], [1575, 220], [1790, 192],
    [2330, 206], [2745, 220], [2945, 190],
    [3440, 200], [3690, 218], [3895, 190],
  ];

  let form, W, H, u, shift, travel = 0, progress = 0, mark, lenis;
  let moving = [];
  const relaid = [], approached = [];
  // A frame as tall as its page never scrolls, however long the page gets.
  // Inside a frame, wait for proof that scrolling happens in here.
  const framed = window !== window.top;
  let scrolls = !framed;

  function scenery() {
    const grass = (...at) => at.map(([x, y]) => `M${x} ${y}l-13-24 19 17 5-31 7 30 17-15-10 23z`).join('');
    const cloud = (x, y, s) => `<path transform="translate(${x} ${y})scale(${s})" d="M0 70a35 35 0 0 1 32-39 52 52 0 0 1 96-10 40 40 0 0 1 58 22 26 26 0 0 1 30 27z"/>`;
    const dots = [[90, 90, 4], [210, 230, 3], [330, 60, 3], [420, 170, 5], [600, 110, 3], [640, 262, 3], [840, 50, 4], [1010, 150, 3], [1200, 170, 4], [1290, 80, 3]];
    const sky = document.createElement('div');
    sky.className = 'sky';
    sky.setAttribute('aria-hidden', 'true');
    sky.innerHTML = `
      <svg class="clouds" viewBox="0 0 3000 400"><g>${cloud(930, 20, .66)}${cloud(1390, 176, 1)}${cloud(1850, 84, 1.1)}${cloud(2400, 110, .8)}</g></svg>
      <div class="dusk"><svg viewBox="0 0 300 900" preserveAspectRatio="none"><path d="M300 0H190C120 40 130 110 170 140 70 150 50 260 130 300 20 320 0 440 90 490 10 530 20 660 110 690 60 740 70 850 120 900H300z"/></svg></div>
      <div class="dark"><svg viewBox="0 0 300 900" preserveAspectRatio="none"><path d="M300 0H250C90 220 0 480 0 900H300z"/></svg>
        <svg class="stars" viewBox="0 0 1400 300">${dots.map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}"/>`).join('')}</svg></div>
      <svg class="sun" viewBox="0 0 2 2"><circle cx="1" cy="1" r="1"/></svg>
      <svg class="hills" viewBox="0 0 4400 340" preserveAspectRatio="none">
        <path class="early"/>
        <path class="late" d="M0 340C140 190 280 90 470 80 680 70 780 150 900 170 1040 70 1260 40 1440 140 1620 90 1820 60 2000 150 2220 60 2520 60 3020 170V340z"/>
      </svg>`;
    stage.prepend(sky);
    const ground = document.createElement('div');
    ground.innerHTML = `<svg class="ground" aria-hidden="true">
      <path class="one" d="M-9999 392H0C300 370 700 372 1400 396V800H-9999z"/>
      <path class="blades" d="${grass([800, 486], [935, 446], [850, 704])}"/>
      <g class="grain"><circle cx="312" cy="642" r="5"/><circle cx="334" cy="655" r="5"/><circle cx="350" cy="637" r="5"/><circle cx="322" cy="669" r="5"/></g>
      <path class="two" d="M955 800C1000 640 1050 384 1260 380 1600 368 1900 384 2400 392V800z"/>
      <path class="three" d="M2000 800C2050 640 2100 380 2310 378 2700 366 3000 380 3500 392V800z"/>
      <path class="four" d="M3050 800C3100 640 3150 386 3370 380 3800 368 4300 378 9999 380V800z"/>
      <path fill="#f5d698" d="M-9999 522H9999V670H-9999Z"/>
    </svg>`;
    track.prepend(ground.firstChild);
    sceneryArt.walk(track.querySelector('.ground'));
    labels.forEach((label, i) => {
      label.style.setProperty('--x', SPOTS[i][0]);
      label.style.setProperty('--y', SPOTS[i][1]);
      const pose = document.createElement('div');
      pose.className = 'pose';
      pose.setAttribute('aria-hidden', 'true');
      label.append(pose);
    });
  }

  // The heading's words, measured from the left end of the yard. Nothing
  // that moves behind them may touch them.
  function introduction() {
    const from = track.getBoundingClientRect();
    const boxes = [...section.querySelectorAll('.heading > *')].map(element => {
      const range = document.createRange();
      range.selectNodeContents(element);
      return range.getBoundingClientRect();
    });
    return {
      right: Math.max(...boxes.map(r => r.right)) - from.left,
      bottom: Math.max(...boxes.map(r => r.bottom)) - from.top,
    };
  }
  // Clouds start to the right of the words, and the hills stay under them.
  // On a wide window the near hills go on until the late ones take over.
  function clearSky() {
    const words = introduction();
    stage.querySelector('.clouds g').setAttribute('transform', `translate(${Math.max(0, words.right / u + 40 - 930)})`);
    const late = (form === 'held' ? .92 : .66) * W / u;
    stage.querySelector('.late').setAttribute('transform', `translate(${late})`);
    let hills = 'M0 190C160 70 330 60 480 150', x = 0;
    do {
      hills += ` ${x + 640} 40 ${x + 860} 10 ${x + 1040} 130 ${x + 1180} 80 ${x + 1330} 90 ${x + 1450} 170 ${x + 1580} 90 ${x + 1760} 70 ${x + 1900} 150`;
      x += 1420;
    } while (x + 480 < late + 330);
    stage.querySelector('.early').setAttribute('d', hills + ` ${x + 600} 200 ${x + 670} 280 ${x + 740} 340H0z`);
    const peak = words.right / u < 480 ? 90 : 54;
    const room = (H - 340 * u - words.bottom - 8) / ((340 - peak) * u);
    const hillsHeight = 340 * u * clamp(.15, room, 1);
    stage.querySelector('.hills').style.height = hillsHeight + 'px';
  }

  // Everything that moves is a function of one number between 0 and 1.
  // The browser can run these from the scroll position by itself. Where it
  // can't, the scroll listener sets the same animations by hand.
  function choreograph() {
    for (const animation of moving) animation.cancel();
    moving = [];
    if (!form) return;
    const held = form === 'held';
    const Clock = held ? window.ViewTimeline : window.ScrollTimeline;
    const timeline = Clock && (held
      ? new Clock({ subject: marker, axis: 'block' })
      : new Clock({ source: scroller, axis: 'inline' }));
    const range = held ? { rangeStart: 'contain 0%', rangeEnd: 'contain 100%' } : {};
    const add = (element, places) => {
      const animation = element.animate(
        places.map(([offset, x, y = 0]) => ({ offset, transform: `translate(${x.toFixed(2)}px,${y.toFixed(2)}px)` })),
        timeline ? { fill: 'both', timeline, ...range } : { fill: 'both', duration: 1000 });
      if (!timeline) animation.pause();
      moving.push(animation);
    };
    const part = name => stage.querySelector(name);
    const across = 300 * u;
    if (held) add(track, [[0, 0], [1, -travel]]);
    if (!held) {
      add(part('.hills'), [[0, 0], [1, -.35 * travel]]);
      add(part('.clouds'), [[0, 0], [1, -.15 * travel]]);
      add(part('.dusk'), [[0, W], [.4, W], [.86, -across], [1, -across]]);
      add(part('.dark'), [[0, W], [.72, W], [1, -across]]);
    }
    // Up from behind the hills on the left, over, and down behind the coop.
    const start = (held ? .57 : .12) * W, end = (COOP - shift) * u - travel;
    const rise = held ? H * .19 : H - 505*u, set = held ? H * .23 : H - 480*u, high = 115*u;
    // It stays below the introduction until that has gone past on the left.
    const words = introduction(), low = words.bottom + 8 + 65 * u;
    const clear = clamp(0, (words.right + 8 + 65 * u - start) / (travel + end - start), 1);
    add(part('.sun'), [...Array.from({ length: 33 }, (_, i) => i / 32), clear].sort((a, b) => a - b).map(t => {
      const y = rise + (set - rise) * t - ((rise + set) / 2 - high) * Math.sin(Math.PI * t);
      const avoid = start > words.right + 65*u ? 0 : low - Math.max(0, t - clear) * 5 * H;
      return [t, start + (end - start) * t, Math.max(y,avoid)];
    }));
    moving.timed = !timeline;
    seek();
  }

  function seek() {
    if (moving.timed) for (const animation of moving) animation.currentTime = progress * 1000;
    // Live pictures cost a little on every frame, seen or not. Birds well
    // out of view, or whose feet have left at the top, go back to stills.
    const { top, bottom } = stripBox();
    const close = !!form && top < 1.5 * innerHeight && bottom > 150 * u;
    let changed = false;
    labels.forEach((label, i) => {
      const x = (SPOTS[i][0] - shift) * u - travel * progress;
      const near = close && x > -.5 * W && x < 1.5 * W;
      changed ||= near !== label.classList.contains('near');
      label.classList.toggle('near', near);
    });
    if (changed) for (const work of approached) work();
  }

  function choose() {
    if (reduced.matches || !CSS.supports('height', '1svh')) return '';
    if (framed && scrolls) scrolls = root.scrollHeight > innerHeight + 1;
    return scrolls && (innerHeight >= 470 || (innerHeight >= 340 && innerWidth >= 560)) ? 'held' : 'strip';
  }

  function layout() {
    const next = choose();
    const width = root.clientWidth;
    if (next === form && width === W && stage.clientHeight === H && onFarm()) return;
    const place = mark;
    form = next;
    section.classList.toggle('yarded', !!form);
    section.classList.toggle('held', form === 'held');
    root.classList.toggle('journey', onFarm());
    route.style.height = marker.style.height = marker.style.top = rail.style.transform = '';
    if (!onFarm() && hen.parentNode === rail) {
      controls.classList.remove('along');
      controls.style.transform = '';
      document.body.append(hen);
      hen.style.removeProperty('--pan');
    }
    W = width;
    H = stage.clientHeight;
    if (form) {
      u = form === 'held' ? Math.min(H, Math.max(W,H*.78)) / 900 : H / 800;
      // Start the yard on the page's own left margin.
      shift = 100 - parseFloat(getComputedStyle(section.querySelector('.heading')).paddingLeft) / u;
      // Stop with the coop well in view. On a very wide window more night
      // follows it, so that the last view is all one ground and runs into
      // the scene below.
      const units = Math.max(Math.min(LENGTH, COOP + Math.max(361,W / u / 2)), W / u + 3260) - shift;
      travel = units * u - W;
      section.style.setProperty('--u', u + 'px');
      section.style.setProperty('--shift', shift);
      track.style.width = units * u + 'px';
      const ground = track.querySelector('.ground');
      ground.setAttribute('viewBox', `${shift} 0 ${units} 800`);
      // The held yard moves by transform, which the browser can't scroll to
      // show a match for Find. So it also stands in the middle of a box that
      // can scroll. That box never stays moved: see found().
      track.style.marginLeft = form === 'held' ? travel + 'px' : '';
      if (onFarm()) {
        const lane = sceneryArt.landscape(W,H,travel,u,shift);
        labels.forEach((label,i) => {
          const [x,y] = SPOTS[i];
          label.style.setProperty('--y',lane(x)+y-205);
        });
        route.style.height = H + end() + 'px';
        marker.style.top = stopAt(flockIndex) + 'px';
        marker.style.height = H + travel + 'px';
        pan();
      } else {
        labels.forEach((label,i) => label.style.setProperty('--y',SPOTS[i][1]));
      }
      rewind();
      clearSky();
    } else {
      travel = 0;
      track.style.width = track.style.marginLeft = '';
    }
    if (!onFarm()) sceneryArt.vertical();
    glide();
    choreograph();
    if (place) restore(place);
    lenis?.resize();
    if (place?.inside) reveal(document.activeElement);
    for (const work of relaid) work();
  }

  // The visitor's place is a section and how far into it they are. Within
  // the yard that is the same step of the walk, whichever form it takes.
  function remember() {
    const { top } = stripBox();
    if (form === 'held') progress = clamp(0, -top / travel, 1);
    if (form === 'strip') progress = clamp(0, scroller.scrollLeft / travel, 1);
    // A strip can be in full view well below the top of a tall window.
    // The last stop can land a fraction of a pixel past its CSS position.
    // Keep the coops as the resize anchor when a phone rotates there.
    if (onFarm() && scrollY <= end() + 1) {
      const inside = scrollY >= W*flockIndex && scrollY <= W*flockIndex+travel;
      const stageX = clamp(0,(scrollY - progress * travel) / W,panels.length - 1);
      const i = Math.floor(stageX);
      mark = { element: panels[i], part: stageX - i, inside, progress, form };
      return;
    }
    const strip = section.getBoundingClientRect();
    const seen = Math.min(strip.bottom, innerHeight) - Math.max(strip.top, 0);
    if (form === 'strip' && seen > .6 * strip.height) {
      mark = { element: section, progress, part: -strip.top / strip.height, inside: true, form };
      return;
    }
    const below = document.querySelectorAll('#install,#questions,footer');
    for (const element of (onFarm() ? below : [...panels, ...below])) {
      const r = element.getBoundingClientRect();
      if (r.bottom > 1) {
        mark = { element, progress, part: -r.top / r.height, inside: element === section && r.bottom >= innerHeight - 1, form };
        return;
      }
    }
  }
  function restore({ element, part, progress: step, inside, form: before }) {
    const r = element.getBoundingClientRect();
    let y = r.top + scrollY + part * r.height;
    progress = step;
    if (form === 'strip') scroller.scrollLeft = step * travel;
    const index = panels.indexOf(element);
    if (onFarm() && index >= 0) y = W * (index + part) + (index >= flockIndex ? step * travel : 0);
    if (inside && onFarm()) y = stopAt(flockIndex) + step * travel;
    if (inside && form === 'strip' && before === 'held') y = r.top + scrollY;
    visit(y);
    seek();
  }

  // Lenis eases the wheel on pages that scroll themselves. The walk has no
  // easing of its own: it only ever reads the page's scroll position.
  let gliding = false, broken = false, expected, settled;
  function glide() {
    const wanted = form === 'held' && !touch.matches && !framed && !broken && window.Lenis;
    if (!wanted) {
      lenis?.destroy();
      lenis = null;
    } else if (!lenis) {
      try {
        lenis = new Lenis({ lerp: .14, anchors: false, gestureOrientation: 'both', virtualScroll: sideways });
      } catch (error) { giveUp(error); }
    }
  }
  // Without Lenis the page scrolls as the browser does it.
  function giveUp(error) {
    broken = true;
    gliding = false;
    const failed = lenis;
    lenis = null;
    reportError(error);
    try { failed?.destroy(); } catch { /* reported above */ }
  }
  function sideways(data) {
    const { deltaX, deltaY, event } = data;
    if (event.type !== 'wheel' || Math.abs(deltaX) <= Math.abs(deltaY)) return true;
    const step = nudge(lenis.targetScroll, deltaX, event.target);
    data.deltaX = step;
    data.deltaY = 0;
    return step !== 0;
  }
  // Keep the credits reachable on a horizontal trackpad, too.
  function nudge(from, delta, target) {
    if (!route.contains(target) && from < end() - 1) return 0;
    return clamp(0, from + delta, root.scrollHeight - innerHeight) - from;
  }
  function advance(now) {
    if (!lenis) return gliding = false;
    // A key, focus, find-in-page or the scroll bar has moved the page since
    // the last frame. That always wins over the rest of a glide.
    try {
      if (Math.abs(scrollY - expected) > 2) lenis.reset();
      if (!lenis.isAnimating) return gliding = false;
      lenis.raf(now);
    } catch (error) { return giveUp(error); }
    expected = scrollY;
    nextFrame(advance);
  }
  function wake(from) {
    // Lenis may not have heard this event yet, so the first frame decides.
    if (gliding || !lenis) return;
    gliding = true;
    expected = from;
    nextFrame(now => {
      if (lenis) lenis.time = now - 1000 / 60;
      advance(now);
    });
  }
  addEventListener('wheel', event => {
    aim = null;
    if (lenis) return wake(scrollY);
    if (form === 'held' && !event.ctrlKey && Math.abs(event.deltaX) > Math.abs(event.deltaY)) {
      scrollBy(0, nudge(scrollY, event.deltaX * (event.deltaMode ? 17 : 1), event.target));
    }
  }, { passive: true });
  addEventListener('keydown', ({ key }) => {
    if (gliding && /^(Arrow|Page|Home|End|Tab| )/.test(key)) lenis.reset();
  }, true);
  // A press takes hold of the page, so what is under it is what gets picked.
  addEventListener('pointerdown', () => { if (gliding) lenis.reset(); }, true);
  let finger;
  route.addEventListener('pointerdown', event => { finger = event.pointerType === 'touch' && !event.target.closest('.shirt') ? event.clientX : null; });
  route.addEventListener('pointermove', event => {
    if (event.pointerType !== 'touch' || finger == null || form !== 'held') return;
    scrollBy(0, nudge(scrollY, finger - event.clientX, stage));
    finger = event.clientX;
  });

  // Bring a bird chosen by keyboard, with the rest of its group if there is
  // room, to the middle of the view.
  function reveal(target) {
    if (!form || !section.contains(target) || !target.matches('input:focus-visible')) return;
    const middle = element => {
      const r = element.getBoundingClientRect();
      return [r.left + r.width / 2 - track.getBoundingClientRect().left, r.width];
    };
    const birds = [...target.closest('.lineup').children].map(middle);
    const [first, last] = [birds[0], birds.at(-1)];
    const wide = last[0] + last[1] / 2 - first[0] + first[1] / 2;
    const centre = wide < W * .94 ? (first[0] + last[0]) / 2 : middle(target.parentElement)[0];
    const step = clamp(0, centre - W / 2, travel);
    if (form === 'strip') return scroller.scrollTo({ left: step, behavior: 'instant' });
    rewind();
    walkTo(step);
  }
  section.addEventListener('focusin', ({ target }) => reveal(target));

  let rest;
  function rewind() {
    if (form !== 'held') return;
    scroller.scrollTop = 0;
    scroller.scrollLeft = travel;
    rest = scroller.scrollLeft;
  }
  // The browser has scrolled the box to show something in it, such as a
  // match for Find. Walk the page there instead.
  let aim;
  function found() {
    if (form !== 'held' || aim != null) return;
    const off = scroller.scrollLeft - rest;
    if (Math.abs(off) < 1 && !scroller.scrollTop) return;
    // The browser aimed at the yard as it was last drawn. It may aim again
    // for a frame, or until the page has loaded, so settle it after that.
    aim = -track.getBoundingClientRect().left;
    rewind();
    if (Math.abs(off) < 1) return aim = null;
    walkTo(aim);
    const settle = () => nextFrame(() => nextFrame(() => {
      rewind();
      if (aim != null) walkTo(aim);
      aim = null;
    }));
    if (document.readyState === 'complete') settle();
    else addEventListener('load', settle, { once: true });
  }
  function walkTo(step) {
    visit(stopAt(flockIndex) + clamp(0, step, travel));
  }
  // Some searches only select their match. Nobody can select words that are
  // out of view by hand, so go there.
  document.addEventListener('selectionchange', () => {
    const range = form && document.getSelection().rangeCount && document.getSelection().getRangeAt(0);
    if (!range || range.collapsed || range.startContainer !== range.endContainer || !track.contains(range.startContainer)) return;
    const { left, right } = range.getBoundingClientRect();
    if (left >= 0 && right <= W) return;
    const step = (left + right - W) / 2 - track.getBoundingClientRect().left;
    if (form === 'strip') scroller.scrollTo({ left: step, behavior: 'instant' });
    else walkTo(step);
  });

  // A page that is loaded again gets its strip back where it was. The
  // browser only remembers how far down the page itself was.
  function keep() {
    if (form !== 'strip') return;
    try { history.replaceState({ ...history.state, yard: progress }, ''); } catch { /* some frames forbid it */ }
  }
  function recall() {
    const place = history.state?.yard;
    if (form === 'strip' && place >= 0) scroller.scrollLeft = place * travel;
  }

  function goTo(el) {
    const i = panels.findIndex(panel => panel.contains(el));
    if (i < 0 || !onFarm()) return;
    visit(stopAt(i));
  }
  route.addEventListener('focusin', e => {
    if (controls.classList.contains('along') && controls.contains(e.target)) return;
    if (e.target.matches(':focus-visible') && !section.contains(e.target)) goTo(e.target);
  });
  document.addEventListener('click', e => {
    const a = e.target.closest('a[href^="#"]');
    if (!a || ['#questions','#install'].includes(a.hash) || !onFarm() || e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
    e.preventDefault();
    const target = a.hash === '#home' ? panels[0] : document.querySelector(a.hash);
    if (location.hash !== a.hash) {
      try { history.pushState(null, '', a.hash); } catch { /* standalone sandbox */ }
    }
    goTo(target);
    target.tabIndex = -1;
    target.focus({ preventScroll: true });
  });
  addEventListener('keydown', e => {
    if (!onFarm() || e.defaultPrevented || e.altKey || e.metaKey || e.ctrlKey || e.target.matches('input')) return;
    if (!['ArrowRight','ArrowLeft'].includes(e.key)) return;
    e.preventDefault();
    visit(clamp(0,scrollY + (e.key === 'ArrowRight' ? 1 : -1)*W*.25,root.scrollHeight - innerHeight));
  });
  function fragment() {
    if (!onFarm()) return;
    const id = location.hash.slice(1);
    const target = id === 'home' ? panels[0] : document.getElementById(id);
    if (target) goTo(target);
  }
  addEventListener('hashchange', fragment);
  scenery();
  layout();
  if (location.hash && performance.getEntriesByType('navigation')[0]?.type === 'navigate') nextFrame(fragment);
  recall();
  remember();
  addEventListener('popstate', recall);
  addEventListener('scroll', event => {
    if (event.target !== document && event.target !== scroller) return;
    if (event.target === scroller && form !== 'strip') {
      if (form) found();
      return;
    }
    pan();
    remember();
    seek();
    // A finger is moving the birds under the page's own: let her step aside.
    if (event.target === scroller) {
      root.classList.add('swiping');
      clearTimeout(settled);
      settled = setTimeout(() => {
        root.classList.remove('swiping');
        keep();
      }, 180);
    }
    if (framed && !scrolls && scrollY > 0) {
      scrolls = true;
      layout();
    }
  }, { passive: true, capture: true });
  addEventListener('resize', layout);
  // The heading takes another width once its own font is in.
  document.fonts.ready.then(() => {
    if (!form) return;
    clearSky();
    choreograph();
  });
  reduced.addEventListener('change', layout);
  touch.addEventListener('change', layout);
  return { labels, onlayout(work) { relaid.push(work); }, onapproach(work) { approached.push(work); }, get form() { return form; }, get unit() { return u; } };
})();

// Each bird in the yard does one thing when it comes into view, played by
// the core in a single simulation that they take turns using.
function yardActs(core, running) {
  const slot = core.launch(0);
  const SCENE = 200, TILT = .544639;
  const acts = {
    peck: { from: .2, lasts: 1.74 },
    look: { from: 7.07, lasts: 2.4 },
    scratch: { from: .2, lasts: 1.2, scroll: [.12, .52] },
    crow: { from: 20.9, lasts: 1.4, wake: .5 },
  };
  const parts = ['peck', 'crow', 'look', 'look', 'scratch', 'peck', 'peck', 'look', 'look', 'scratch', 'look', 'peck'];
  const birds = walk.labels.map((label, i) => ({
    id: i, act: acts[parts[i]], layer: label.querySelector('.pose'), label,
    height: label.dataset.body === 'rooster' ? 107.5 : label.dataset.body === 'chick' ? 46 : 84,
    heading: label.dataset.body === 'rooster' ? 2.7 : .4,
  }));
  for (const bird of birds) bird.paint = pictures(core, slot, bird.layer, SCENE);
  let current, elapsed, last, frame, timer, point, density;
  const safePlay = guarded(play);

  function step(dt, x, y, scroll = 0, detail = .05) {
    core.step(slot, dt, x, y, 0, 0, scroll, SCENE, SCENE, detail);
    while (core.take_cue(slot) !== -1n) { /* the yard is silent */ }
  }
  // Put the bird on its spot, facing the way its still picture does, and let
  // it settle into the pose that its act starts from.
  function pose(bird) {
    core.restart(slot);
    core.choose(slot, bird.id, true);
    const gap = .62 * bird.height;
    step(0, SCENE / 2 + gap, SCENE * .75);
    const angle = Math.atan2(Math.sin(bird.heading) * TILT, Math.cos(bird.heading));
    const reach = gap / Math.hypot(Math.cos(angle), Math.sin(angle) / TILT);
    point = [SCENE / 2 + reach * Math.cos(angle), SCENE * .75 + reach * Math.sin(angle)];
    for (let i = 0; i < 20; i++) step(1 / 60, ...point);
    for (let t = bird.act.from; t > 0; t -= .1) step(Math.min(t, .1), ...point);
    density = 150 * walk.unit / 84 * Math.min(2, devicePixelRatio);
    step(0, ...point, 0, density);
    bird.paint(false);
    bird.posed = true;
    bird.label.classList.add('posed');
  }
  function play(now) {
    frame = null;
    if (!running() || !walk.form) return stop();
    const dt = Math.min(.05, (now - (last ?? now)) / 1000);
    last = now;
    const { act } = current;
    const before = elapsed;
    elapsed += dt;
    const hit = t => before < t && elapsed >= t;
    const scroll = act.scroll?.some(hit) ? -1 : 0;
    const [x, y] = point;
    step(dt, act.wake && hit(act.wake) ? x + 8 : x, y, scroll, density);
    current.paint(false);
    if (elapsed < act.lasts) return frame = nextFrame(safePlay);
    current.done = true;
    current = null;
    next(240);
  }
  function still(bird) {
    bird.done = true;
    bird.label.classList.remove('posed');
  }
  function stop() {
    cancelFrame(frame);
    if (current) current.posed = false;
    current = frame = null;
  }
  function next(wait = 60) {
    clearTimeout(timer);
    timer = setTimeout(() => {
      if (current || !running() || !walk.form) return;
      current = birds.find(bird => bird.seen && !bird.done);
      if (current) {
        pose(current);
        elapsed = 0;
        last = null;
        frame = nextFrame(safePlay);
        return;
      }
      // Get the ones close by ready. Rusty should be asleep when he appears.
      const coming = birds.find(bird => !bird.posed && !bird.done && bird.label.classList.contains('near'));
      if (coming) {
        pose(coming);
        next();
      }
    }, wait);
  }
  const watch = new IntersectionObserver(entries => {
    for (const { target, isIntersecting, intersectionRatio } of entries) {
      const bird = birds[walk.labels.indexOf(target)];
      bird.seen = intersectionRatio >= .95;
      // Out of sight in the middle of it. That was her one time.
      if (!isIntersecting && bird === current) {
        still(bird);
        stop();
      }
    }
    next();
  }, { threshold: [0, .95] });
  for (const { label } of birds) watch.observe(label);
  walk.onlayout(() => {
    stop();
    for (const bird of birds) {
      if (bird.done) still(bird);
      bird.posed = false;
    }
    next();
  });
  walk.onapproach(() => next());
  next();
  return () => {
    if (running()) next();
    else stop();
  };
}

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
