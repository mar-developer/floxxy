// The farm is an orthographic model. X and Y run along the two furrows,
// Z is height. Keep each volume separate for the walking bird's depth.
export function farmPieces() {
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
