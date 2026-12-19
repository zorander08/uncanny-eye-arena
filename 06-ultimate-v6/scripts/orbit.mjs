// Optional offline authoring step (ImageMagick 6). The eyeball is never sampled.
import {execFileSync} from 'node:child_process';
import {writeFileSync} from 'node:fs';
const src=execFileSync('convert',['art/orbit.jpg','-resize','768x512!','-colorspace','gray','-depth','8','gray:-']);
// x, underside of upper rim, top of lower rim, brow centre, in reference pixels
const keys=[[0,288,288,187],[150,288,288,163],[194,288,289,152],[200,282,297,150],[222,271,299,144],[250,257,301,137],[280,233,307,130],[310,216,313,126],[350,207,319,118],[390,206,320,109],[430,209,317,99],[465,222,309,91],[495,239,296,88],[525,254,277,87],[540,261,266,88],[570,260,260,93],[620,250,250,108],[690,246,246,143],[768,240,240,162]];
const dst=Buffer.alloc(768*480);
for(let x=0;x<768;x++){
 const k=keys.findIndex(a=>a[0]>x), a=keys[k-1],b=keys[k];
 const [,u,l,brow]=a.map((v,i)=>v+(b[i]-v)*(x-a[0])/(b[0]-a[0]));
 for(let j=0;j<480;j++){
 const y=j<120?brow+j-120:j<256?brow+(u-brow)*(j-120)/135:l+j-256;
 const r=Math.max(0,Math.min(510,y)),p=Math.floor(r)*768+x;
 dst[j*768+x]=Math.round(src[p]+(src[p+768]-src[p])*(r%1));
 }
}
writeFileSync('unified-rust/crates/uncanny-eye-core/src/orbit.luma',dst);
