/* Anmelde-Szene „Graugraben III“, von Linus mit ChatGPT erstellt (19.12.2026),
   unverändert übernommen. Eingebunden über src/rahmen/Torszene.svelte. */
/* Graugraben III | 1672 × 941 world coordinates -> 1920 × 1080 */
(()=>{
'use strict';
const base=document.currentScript.src;
const files='ferne mauer links rechts korridor wacheL wacheR standarte rumpf oberarm unterarm kopf hand siegel'.split(' ');
const {sin,cos,PI,exp,pow,abs}=Math, tau=2*PI;
const sat=x=>Math.min(1,Math.max(0,x)), smooth=x=>sat(x)**2*(3-2*sat(x));
const ramp=(s,a,b)=>smooth((s-a)/(b-a)), pulse=(s,a,b,c,d)=>ramp(s,a,b)*(1-ramp(s,c,d));
let seed=310;
function rand(){seed=(seed*1664525+1013904223)>>>0;return seed/4294967296}
function surface(w,h){let c=document.createElement('canvas');c.width=w;c.height=h;return c}
function fogTexture(){
 const c=surface(256,256),g=c.getContext('2d'),im=g.createImageData(256,256);
 const grids=[4,8,16,32,64].map(n=>[n,Array.from({length:(n+1)**2},rand)]);
 for(let y=0;y<256;y++)for(let x=0;x<256;x++){
   let f=0;
   for(const [n,data] of grids){
    let u=x*n/256,v=y*n/256,i=Math.floor(u)+Math.floor(v)*(n+1);
    let a=smooth(u%1),b=smooth(v%1);
    f+=((data[i]*(1-a)+data[i+1]*a)*(1-b)+(data[i+n+1]*(1-a)+data[i+n+2]*a)*b)/Math.sqrt(n);
   }
   let k=(y*256+x)*4;
   im.data.set([191,193,206,255*sat((f-.46)*2)*sat(1-((x-128)**2+(y-128)**2)/16384)**2],k)
 }
 g.putImageData(im,0,0);return c;
}
window.Graugraben=async function(canvas,{onBlack=()=>{},reduced=matchMedia('(prefers-reduced-motion: reduce)').matches,volume=1}={}){
 const images={};
 await Promise.all(files.map(async name=>{
   let img=new Image();img.src=new URL('ebenen/'+name+'.png',base).href;await img.decode();images[name]=img;
 }));
 canvas.width=1920;canvas.height=1080;
 const ctx=canvas.getContext('2d',{alpha:false}),fog=fogTexture(),actor=surface(980,920),lock=surface(196,190);
 const smoke=surface(256,256),sg=smoke.getContext('2d');sg.drawImage(fog,0,0);sg.globalCompositeOperation='source-in';sg.fillStyle='#06030e';sg.fillRect(0,0,256,256);let g=ctx;
 const dust=Array.from({length:148},()=>[rand(),rand(),rand(),rand()]);
 const tracks=['wind','tor','melodie'].map(n=>new Audio(new URL('ton/'+n+'.wav',base).href));
 tracks[0].loop=tracks[2].loop=true;
 let music=true,master=Math.min(1,Math.max(0,volume));
 const setLevels=(q,s)=>{
   tracks[1].volume=master;
   tracks[0].volume=master*.45*(1-q)*(1-ramp(s,reduced?0:3.2,reduced ? .46:4.8));
   tracks[2].volume=music ? master*.47*(1-q)*(1-ramp(s,0,reduced ? .46:1.75)):0;
 };
 let sound=false,origin=performance.now(),start=null,raf,ended=false,dead=false;
 let mx=0,my=0,px=0,py=0,last=origin,quietAt=31+rand()*22,quakeAt=10+rand()*8;
 function point(e){
   let r=canvas.getBoundingClientRect();mx=sat((e.clientX-r.left)/r.width)*2-1;my=sat((e.clientY-r.top)/r.height)*2-1;
 }
 function center(){mx=my=0}
 canvas.addEventListener('pointermove',point);canvas.addEventListener('pointerleave',center);
 function glow(x,y,r,color,a,ratio=1){
   if(a<.002)return;
   g.save();g.translate(x,y);g.scale(1,ratio);
   const p=g.createRadialGradient(0,0,0,0,0,r);
   p.addColorStop(0,color);p.addColorStop(1,'transparent');
   g.globalAlpha*=sat(a);g.globalCompositeOperation='lighter';g.fillStyle=p;g.fillRect(-r,-r,2*r,2*r);g.restore();
 }
 function mist(x,y,w,h,alpha,black=false){
   if(alpha<=.001)return;
   g.save();g.globalAlpha*=sat(alpha);
   
   g.drawImage(black?smoke:fog,x-w/2,y-h/2,w,h);g.restore()
 }
 function segment(x,y,u,v,col,w){
   g.beginPath();g.moveTo(x,y);g.lineTo(u,v);g.strokeStyle=col;g.lineWidth=w;g.stroke()
 }
 function ring(x,y,r,col,w){
   g.beginPath();g.arc(x,y,r,0,tau);g.strokeStyle=col;g.lineWidth=w;g.stroke()
 }
 function environment(t,q){
   g.drawImage(images.ferne,0,0);
   // Refraction bands and incandescent streaks on the lava falls.
   for(const [x,y,w,h] of [[686,0,39,106],[1398,156,62,351]]){
     for(let j=0;j<h;j+=5){
       let dx=1.5*sin(j*.08+t*2)+.9*cos(j*.27-t*4);
       g.drawImage(images.ferne,x-12,y+j,w+25,5,x-12+dx,y+j,w+26,5.4)
     }
     glow(x+w*.5,y+h*.54,w*1.6,'#ff4407',.18+.07*sin(3*t),2);
     for(let j=0;j<20;j++){
       let v=(j*.618+t*(.24+j*.018))%1,u=x+w*(.15+.68*(j*.38%1)) + sin(v*9+j)*3;
       g.globalAlpha=.27*sin(PI*v);segment(u,y+h*v,u+1,y+h*v+12,'#ffdf67',1+j%2)
     }g.globalAlpha=1;
   }
   for(let j=0;j<9;j++){
     let p=(j*.38+t*.074)%1;
     mist(1310+150*p+62*sin(j),554-p*392,337,249,sin(PI*p)*.42)
   }
   for(let i=0;i<60;i++){
     let p=(t*.075+i*.671)%1;
     let x=1310+152*sin(i*7)+108*p;
     glow(x,720-550*p,2+i%4,'#ff6a1e',sin(p*PI)*.7);
   }
 }
 function banner(t){
   // Rows stay pinned at the pole. Delayed gusts move the free hem.
   for(let y=0;y<480;y+=4){
     let p=sat((y-60)/420),phase=t*1.83-y/80;
     let dx=p*(sin(phase)*5+sin(phase*.5)*7+2*sin(phase*2.7));
     let w=248-p*(1+sin(phase+.8))*3;
     g.drawImage(images.standarte,0,y,248,4,284+dx,54+y,w,4.4)
   }
 }
 function guards(t){
   for(const [name,x,w,eyes] of [['wacheL',378,237,533],['wacheR',1071,170,1154]]){
     g.save();g.translate(eyes,778);g.scale(1,.17);
     let shade=g.createRadialGradient(0,0,5,0,0,108);shade.addColorStop(0,'#000c');shade.addColorStop(1,'transparent');
     g.fillStyle=shade;g.fillRect(-108,-108,216,216);g.restore();
     g.drawImage(images[name],x,304);
     let b=sat(1-abs(((t+(x===378?2:0))%(x===378?5.8:7.3))-.11)/.11);
     if(b&&!reduced)for(let k of [-6,6]){
       g.fillStyle='#160f10';g.beginPath();g.ellipse(eyes+k,443,5,2.4*b,0,0,tau);g.fill()
     }
     glow(eyes+(x===378?26:-26),505,39,'#ff771f',.09+.06*sin(t*4+x)+.03*cos(t*9),1.4);
   }
 }
 function magic(t,s,x,y,q){
   const charge=pulse(s,0,.4,.52,.9),a=(1-ramp(s,.39,.61))*(1-q);
   if(!a)return;
   g.save();g.globalAlpha=a;g.globalCompositeOperation='lighter';
   glow(x,y,100,'#92f627',.37+charge*.38);
   for(let j=0;j<25;j++){
     g.beginPath();
     for(let i=0;i<=49;i++){
       let p=i/49,u=x-65*p+sin(p*11-t*1.8)*p*34+sin(p*16+j*.33+t*3)*(10+13*p);
       let v=y-p*161+sin(j*3+p*8+t)*11;
       if(i)g.lineTo(u,v);else g.moveTo(u,v)
     }
     let grad=g.createLinearGradient(x,y,x,y-155);grad.addColorStop(0,'#cfff5042');grad.addColorStop(1,'#67ff2500');
     g.strokeStyle=grad;g.lineWidth=.6+j%4;g.stroke()
   }
   for(let i=0;i<34;i++){
     let p=(t*.51+i*.38)%1;
     glow(x-p*57+sin(i+p*9)*33,y-p*142,1+i%4,'#cbff66',sin(p*PI))
   }
   glow(x,y,27+charge*23,'#bcff31',.95);glow(x,y,12+charge*11,'#ffffac',1);g.restore()
 }
 // Time since successful login, shoulder, forearm and wrist angles in radians.
 const keys=[
   [0,0,0,0],[.32,-.047,-.045,.06],[.78,.086,.22,.11],
   [1.01,.128,.156,.085],[1.27,.345,-.398,-.175],
   [1.40,.366,-.473,-.228],[1.66,.301,-.36,-.126],
   [2.05,.272,-.316,-.142],[2.65,.096,-.128,-.072],
   [3.36,-.013,.018,.009],[3.93,0,0,0]
 ];
 function pose(time){
   let i=0;
   while(i<keys.length-2&&keys[i+1][0]<time)i++;
   let a=keys[i],b=keys[i+1],p=sat((time-a[0])/(b[0]-a[0]));
   return [1,2,3].map(k=>{
     let before=keys[Math.max(0,i-1)],after=keys[Math.min(keys.length-1,i+2)];
     let m=(b[k]-before[k])*(b[0]-a[0])/(b[0]-before[0]);
     let n=(after[k]-a[k])*(b[0]-a[0])/(after[0]-a[0]);
     return a[k]+(b[k]-a[k])*smooth(p)+p*(1-p)*((1-p)*m-p*n)
   })
 }
 function joint(x,y,dx,dy,a){return [x+cos(a)*dx-sin(a)*dy,y+sin(a)*dx+cos(a)*dy]}
 function bones(time,t){
   let [upper,lower,wrist]=pose(time);
   wrist+=.014*sin(t*1.88);
   const elbow=joint(365,870,-185,450,upper);
   const cuff=joint(...elbow,-16,-357,lower);
   const orb=joint(...cuff,-36,-336,lower+wrist);
   return {upper,lower,wrist,elbow,cuff,orb}
 }
 function arvid(t,s,q,time){
   const lift=pulse(time,.04,1.08,1.24,1.63),look=pulse(time,.1,1.1,2.4,3.3);
   const breath=2.1*sin(t*1.62)+.47*sin(t*3.1);
   const {upper,lower,wrist,elbow,cuff,orb}=bones(time,t);
   g=actor.getContext('2d');g.clearRect(0,0,980,920);
   g.save();g.translate(370,0);g.scale(.57,.57);g.translate(0,breath);
   g.save();g.translate(365,870);g.rotate(upper);g.translate(-365,-870);
   g.drawImage(images.oberarm,0,700);g.restore();
   g.save();g.translate(663,480);g.rotate(-look*.045+.003*sin(t));g.translate(-663,-480);
   g.drawImage(images.kopf,300,0,724,549);
   // Two lid arcs cover each eye, with a tiny moving iris highlight.
   let b=Math.max(pulse(t%6.8,2,2.085,2.126,2.24),pulse(s,.22,.295,.33,.41));
   for(const [x,y,w,h] of [[588,264,25,9],[493,293,10,7]]){
     g.save();g.translate(x,y);g.rotate(-.16);
     if(!b){g.fillStyle='#263116';g.beginPath();g.arc(-4-look*6+sin(t*.82)*1.5,0,4,0,tau);g.fill();glow(-2-look*6,-2,2,'#deff7e',.7)}
     if(b){g.beginPath();g.ellipse(0,0,w,h*b,0,0,tau);g.fillStyle='#8c5a40';g.fill();segment(-w,1,w,1,'#301913',2*b)}
     g.restore()
   }
   for(let [x,y,a,l] of [[552,167,-130,189],[656,154,-98,183],[740,191,-64,187],[706,219,-18,238],[790,278,34,159],[791,328,67,113],[600,141,-124,121],[529,160,-118,89]]){
     for(let j=0;j<6;j++){
       let u=sin(t*2.36+x+j*.16)*10+cos(t*3.7+x)*5,v=sin(t*2+x)*9;
       g.beginPath();g.moveTo(x,y+j*3);g.bezierCurveTo(x+65,y+a*.93,x+l-39,y+a+53+u,x+l+v,y+a+u+j*2);
       g.bezierCurveTo(x+l-39,y+a+55+u,x+65,y+a*.93+4,x,y+j*3);
       g.fillStyle=['#86c778a0','#1b401ddf','#447e3fde'][j%3];g.fill();
     }
   }
   g.restore();
   g.drawImage(images.rumpf,0,410,1024,1126-breath*2);
   g.save();g.translate(...cuff);g.rotate(lower);
   g.save();g.rotate(wrist);g.drawImage(images.hand,-164,-423,300,478);g.restore();
   g.drawImage(images.unterarm,-164,-43);g.restore();
   g.restore();
   // Local colour spill on the actor's alpha only.
   g.globalCompositeOperation='source-atop';
   let x=370+.57*orb[0],y=.57*(orb[1]+breath);
   let spill=g.createRadialGradient(x,y,3,x,y,460);
   spill.addColorStop(0,'#b3ff39');spill.addColorStop(1,'#95ff1100');
   g.globalAlpha=(.30+.047*sin(t*5)+.028*sin(t*8)+lift*.27)*(1-q)*(1-ramp(s,.56,1));
   g.fillStyle=spill;g.fillRect(0,0,980,920);
   g.globalAlpha=.11+.25*q;g.fillStyle='#09101a';g.fillRect(0,0,980,920);
   g.globalAlpha=1;g.globalCompositeOperation='source-over';g=ctx;
   g.drawImage(actor,812,95);
   magic(t,s,x+812,y+95,q)
 }

 function spell(t,s){
   if(s<.4||s>1.8)return;
   for(let j=0;j<68;j++){
     let p=(s-.4)*2-j*.005;
     if(p<0||p>1)continue;
     let o=bones(1.30,t).orb;
     let x=844+(1182+.57*o[0]-844)*(1-p);
     let y=453+(95+.57*o[1]-453)*(1-p)-58*sin(PI*p)+10*sin(j*.3)*sin(PI*p);
     glow(x,y,24-j*.3,'#9bff24',.24*(1-j/68));glow(x,y,6,'#efffad',.54)
   }
   glow(844,453,200,'#afff45',pulse(s,.83,.94,1,1.56)*.86)
 }
 function seals(t,s,q){
   if(s>=3.3)return;
   let unlock=ramp(s,.91,1.22),explode=ramp(s,2.38,2.91);
   g.save();
   g.globalAlpha=1-ramp(s,2.32,2.75);
   for(let i=0;i<32;i++){
     let a=tau*i/32;
     const x=844+149*cos(a),y=453+209*sin(a);
     let k=ramp(s,1+abs(sin(a))*.3,1.55+abs(sin(a))*.29);
     const col=k>.6?'#ceff89':'#fb9b4a';
     glow(x,y,27,k>.6?'#83ff20':'#ff660a',k*.41);
     g.save();g.translate(x,y);g.rotate(a+PI/2);g.globalAlpha*=.08+.91*k;
     segment(0,-9,0,9,col,1.5);segment(-6,-3,0,-8,col,1.4);
     segment(0,i%2?7:-7,6,0,col,1.4);segment(-5,5,i%3?5:-1,i%3?1:-2,col,1.3);
     g.restore()
   }
   for(const dir of [-1,1])for(const vert of [-1,1]){
     for(let i=0;i<23;i++){
       let p=i/22,x=844+dir*(45+151*p),y=453+vert*(23+205*p)+sin(p*PI)*29;
       let vanish=ramp(s,1.65+p*.46,1.97+p*.46);
       if(vanish>0&&vanish<1){
         mist(x+14*sin(i),y-57*vanish,132,165,sin(vanish*PI)*.89,true);
         
       }
       if(vanish>=1)continue;
       g.save();g.globalAlpha*=.89*(1-vanish);g.translate(x,y);
       g.rotate(Math.atan2(205*vert+91*cos(p*PI),dir*151));
       g.beginPath();g.ellipse(0,0,10,i%2?2:5.5,0,0,tau);
       g.strokeStyle='#03030a';g.lineWidth=5;g.stroke();g.strokeStyle=unlock>.5?'#607349':'#47414a';g.lineWidth=1.6;g.stroke();g.beginPath();g.ellipse(0,0,10,i%2?2:5.5,0,3.8,5.5);g.strokeStyle=unlock>.5?'#b4d485':'#8c7972';g.lineWidth=.85;g.stroke();g.restore()
     }
   }
   g.restore();
   let l=lock.getContext('2d');l.clearRect(0,0,196,190);l.drawImage(images.siegel,0,0);
   l.save();l.globalCompositeOperation='source-atop';l.fillStyle=q>.1?'#0c090a':'#6ada12';l.globalAlpha=sat(.49*unlock+q*.96);l.fillRect(0,0,196,190);l.restore();
   g.save();g.translate(844,453);g.rotate(1.7*ramp(s,2.02,2.52));g.globalAlpha=1-explode;
   if(!explode)g.drawImage(lock,-98,-95);
   else for(let j=0;j<12;j++){
     let a=j*tau/12;
     g.save();g.translate(120*cos(a)*explode,120*sin(a)*explode+86*explode**2);g.rotate(explode*(j%3-1));
     g.beginPath();g.moveTo(0,0);g.arc(0,0,142,a,a+tau/12);g.clip();g.drawImage(lock,-98,-95);g.restore()
   }
   g.restore();
   glow(844,453,104,unlock?'#aaff21':'#ff6015',(.24+.09*sin(t*3)+unlock*.32)*(1-explode)*(1-q));
   glow(844,453,210,'#eaffb2',pulse(s,2.35,2.43,2.45,2.83)*.91);
   for(let j=0;j<70&&s>2.36;j++){
     const v=(s-2.36),a=j*2.4,r=v*(74+j*4);
     glow(844+r*cos(a),453+r*sin(a)+v*v*175,2+j%5,'#c7ff60',1-ramp(v,.22,.85))
   }
 }
 function door(img,hinge,dir,angle){
   const w=img.width;
   if(angle===0){g.drawImage(img,dir>0?hinge:hinge-w,177);return}
   const project=u=>{
     const k=1080/(1080+u*sin(angle));
     return [hinge+dir*u*cos(angle)*k,530-353*k,584*k];
   };
   const [end,top,h]=project(w);
   g.save();g.beginPath();g.moveTo(hinge,177);g.lineTo(end,top);g.lineTo(end,top+h);g.lineTo(hinge,761);g.closePath();g.clip();
   for(let i=0;i<w;i+=2){
     const [x,y,height]=project(i), nx=project(i+2)[0];
     g.drawImage(img,dir>0?i:w-i-2,0,2,584,Math.min(x,nx)-.32,y-1,abs(nx-x)+.64,height+2);
   }
   g.fillStyle='rgba(0,0,0,'+(.82*pow(sin(angle),3))+')';g.fillRect(630,177,426,584);g.restore();
   segment(end,top,end,top+h,'#15141c',8*sin(angle));
   segment(end+3*dir,top,end+3*dir,top+h,'#664734',sin(angle))
 }
 function air(t,s,quake){
   for(let i=0;i<13;i++){
     let p=(t*.044+i*.31)%1;
     mist(165+p*1256,778+68*sin(i*.27)-36*p,365,110,sin(p*PI)*.23)
   }
   if(s>2.8)for(let i=0;i<12;i++){
     let p=sat((s-2.8)*.77-i*.034);
     mist(841+sin(i*12)*212*p,749+p*61,250+265*p,69+67*p,sin(p*PI)*.47)
   }
   for(let [a,b,c,d] of dust){
     let p=(a+t*(.046+c*.064))%1;
     if(d>.32){
       g.fillStyle='rgba(239,196,151,'+.55*sin(p*PI)+')';g.fillRect(1200*p,778+170*b+6*sin(t+a),1+3*c,.9)
     }else{
       glow(a*1650+75*sin(p*4+a*14),918-590*p,2+c*2,'#ff741b',sin(p*PI)*.71)
     }
     if(quake>0&&quake<2.4){
       let v=sat((quake-b*.48)*.55);
       glow(356+865*a+24*v,116+c*64+v*v*633,1+d*1.6,'#cf9861',.58*sin(PI*v))
     }
   }
 }
 function render(t,s,time){
   const evt=s<0&&!reduced?t-quietAt:-100;
   const q=pulse(evt,0,.7,2.82,4.12);
   const tremor=s<0?t-quakeAt:s-2.68;
   const shake=pulse(tremor,0,.14,.23,1)*1.6;
   const flight=ramp(s,3.04,5.08), zoom=1+6.6*flight**2;
   const zInside=zoom<=3.97?zoom:3.97+(zoom-3.97)*.65;
   const angle=1.547*ramp(s,2.76,4.24);
   const cx=836+8*flight,cy=470.5+62*flight;
   g.fillStyle='#000';g.fillRect(0,0,1920,1080);
   function layer(z,depth){
     g.save();g.translate(960+sin(t*76)*shake,540+cos(t*64)*shake);
     g.scale(z*1.022*1920/1672,z*1.022*1080/941);
     g.translate(-cx+px*depth,-cy+py*depth*.52)
   }
   if(zoom<4.2){
     layer(1+(zoom-1)*.86,1);environment(t,q);g.restore()
   }
   if(angle>0){
     layer(zInside,3);
     if(zoom<4){
       g.beginPath();g.rect(628,175,430,588);g.clip()
     }
     g.drawImage(images.korridor,621,169,446,598);
     for(let i=0;i<5;i++)mist(747+42*i+25*sin(t+i),539+12*sin(t*.4+i),165,41,.19);
     g.restore()
   }
   if(zoom<4.22){
     layer(zoom,4);g.drawImage(images.mauer,0,0);
     door(images.links,630,1,angle);door(images.rechts,1056,-1,angle);seals(t,s,q);g.restore();
     layer(zoom*1.001,5);banner(t);g.restore();
     layer(1+(zoom-1)*1.19,7);guards(t);g.restore();
     layer(zoom,4);g.globalAlpha=1-ramp(s,3.8,4.27);air(t,s,tremor);g.restore()
   }
   if(zoom<2.35){
     layer(1+(zoom-1)*2.1,14);arvid(t,s,q,time);g.restore();
     layer(zoom,4);spell(t,s);g.restore()
   }
   let vignette=g.createRadialGradient(960,510,330,960,510,1190);
   vignette.addColorStop(0,'#00000000');vignette.addColorStop(1,'#03020a99');g.fillStyle=vignette;g.fillRect(0,0,1920,1080);
   g.fillStyle='rgba(0,0,0,'+sat(q*.49+ramp(s,4.54,5.12))+')';g.fillRect(0,0,1920,1080);
   return q
 }
 function frame(now){
   let t=(now-origin)/1000,s=start===null?-1:Math.max(0,(now-start)/1000);
   let blend=1-exp(-Math.max(0,now-last)/190);last=now;
   px+=(mx*(1-ramp(s,0,.5))-px)*blend;py+=(my*(1-ramp(s,0,.5))-py)*blend;
   if(t>quietAt+4.2)quietAt=t+43+rand()*53;
   if(t>quakeAt+2.6)quakeAt=t+15+rand()*19;
   // Stretch only the gathering phase. Impact is at 1.80 s.
   const cue=s<0?-1:s<1.3?s*.4/1.3:s-.9;
   let q=render(reduced?0:t,reduced?-1:cue,reduced?-1:s);
   if(reduced&&s>=0){g.fillStyle='rgba(0,0,0,'+sat(s/.46)+')';g.fillRect(0,0,1920,1080)}
   if(sound)setLevels(q,reduced?s:cue);
   if(s>=(reduced ? .5:6.08)){ended=true;tracks.forEach(a=>a.pause());onBlack();return}
   if(!reduced||start!==null)raf=requestAnimationFrame(frame);
 }
 const play=a=>a.play().catch(()=>{});
 frame(origin);
 return {
   audio(on){sound=!!on;if(!sound)tracks.forEach(a=>a.pause());else if(!ended&&!dead){setLevels(0,-1);play(tracks[0]);play(tracks[2]);if(start!==null&&!reduced){tracks[1].currentTime=(performance.now()-start)/1000;play(tracks[1])}}},
   volume(v){master=Math.min(1,Math.max(0,+v||0));if(sound&&!ended)setLevels(0,-1);else tracks[1].volume=master},
   music(on){music=!!on;if(!music)tracks[2].volume=0;else if(sound&&!ended)setLevels(0,-1)},
   open(){if(dead||ended||start!==null)return;start=performance.now();if(sound&&!reduced){tracks[1].currentTime=0;play(tracks[1])}if(reduced)raf=requestAnimationFrame(frame)},
   reset(){if(dead)return;cancelAnimationFrame(raf);ended=false;start=null;origin=last=performance.now();quietAt=31+rand()*22;quakeAt=10+rand()*8;tracks[1].pause();if(sound){play(tracks[0]);play(tracks[2])}frame(origin)},
   silence(){if(!dead&&!ended&&start===null)quietAt=(performance.now()-origin)/1000},
   destroy(){dead=true;cancelAnimationFrame(raf);tracks.forEach(a=>a.pause());canvas.removeEventListener('pointermove',point);canvas.removeEventListener('pointerleave',center)}
 };
};
})();



