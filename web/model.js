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
