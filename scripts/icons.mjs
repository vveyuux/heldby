// node scripts/icons.mjs [out.json]: merge free icon sets into src-tauri/icon-set/icons.json, the list the app embeds
import fs from 'node:fs';import assert from 'node:assert';import os from 'node:os';import path from 'node:path';
import {createHash} from 'node:crypto';import {execFileSync} from 'node:child_process';
const OUT=process.argv[2]||new URL('../src-tauri/icon-set/icons.json',import.meta.url);
// pinned: the folder to unpack into, the package, its version and the integrity the registry publishes for it
const packs=[
 ['si','simple-icons','16.38.0','sha512-B0Wws90eL0Fm65aH35CA8kM+7/Zzgsaytt0DndBx7VFm3+o9HurVIVRQZ1hvqqYYIyNJq7ycn3kQm2v2FhiWSQ=='],
 ['lobe','@lobehub/icons-static-svg','1.107.0','sha512-eCcev8PGmtOMm67S/bzLHM/XH9XOMbdv5PW8h2gfpT7O81DbD+dz+91+I5P9YPS1HdLXViXFsHZH/jUBBvJNcA=='],
 ['ic-devicon-plain','@iconify-json/devicon-plain','1.2.87','sha512-rhXifXIwOPYc3D8qfqnBPvkeCNIeFr5USlnwxVc0OqdK7j6QGJn3erzQit09zO5LsIShPa6rMWX2HbUnyfXAiA=='],
 ['ic-devicon','@iconify-json/devicon','1.2.96','sha512-rfvESd26aFnYh9xz1WOXthKedy7D2ylrVs/FLJgRFmKeboa+LC16H5zNBbkKkBBSLwnXLKN7t7hAauR4O2I3cw=='],
 ['ic-logos','@iconify-json/logos','1.2.21','sha512-iGTg0qaVfEvrmz7Cml9zDlv8S5wSOjn9Jg4MoTml9o/GKpMDbeF/tgtbPfR7/0UhzMnBfmmiKeyG6hlR3KpaaA=='],
];
const B=fs.mkdtempSync(path.join(os.tmpdir(),'heldby-icons-'));
process.on('exit',()=>fs.rmSync(B,{recursive:true,force:true}));
// unpacked and only read: nothing of a package is run
for(const [dir,name,version,integrity] of packs){
 const res=await fetch(`https://registry.npmjs.org/${name}/-/${name.split('/').pop()}-${version}.tgz`);assert(res.ok,`${name}: HTTP ${res.status}`);
 const tgz=Buffer.from(await res.arrayBuffer());assert.equal('sha512-'+createHash('sha512').update(tgz).digest('base64'),integrity,name);
 fs.mkdirSync(`${B}/${dir}`);fs.writeFileSync(`${B}/${dir}.tgz`,tgz);execFileSync('tar',['-xzf',`${B}/${dir}.tgz`,'-C',`${B}/${dir}`]);
}
const read=f=>fs.readFileSync(`${B}/${f}`,'utf8'),json=f=>JSON.parse(read(f));
const norm=s=>s.toLowerCase().replace(/\+/g,'plus').replace(/#/g,'sharp').replace(/[^a-z0-9]/g,'');
const out=[],seen=new Set(),add=(i,...names)=>{const n=names.map(norm).filter(Boolean);if(n.some(x=>seen.has(x)))return;n.forEach(x=>seen.add(x));out.push(i)};
const rgb=h=>[0,2,4].map(i=>parseInt(h.slice(i,i+2),16));
// brand colour of a set that ships none: the fill covering most path data in its coloured twin, greys last
const main=svg=>{const c={};for(const m of svg.matchAll(/#([0-9a-f]{6}|[0-9a-f]{3})\b/gi)){let h=m[1];if(h.length==3)h=[...h].map(x=>x+x).join('');const v=rgb(h),s=Math.max(...v)-Math.min(...v);c[h.toUpperCase()]=(c[h.toUpperCase()]||0)+1+s/40}return Object.entries(c).sort((a,b)=>b[1]-a[1])[0]?.[0]||''};
const inner=s=>s.replace(/^[\s\S]*?<svg[^>]*>/,'').replace(/<\/svg>\s*$/,'').replace(/<title>.*?<\/title>/,'');
// licences that forbid commercial use or changes, or that need their own reading
const skip=/NC|ND|SA|GPL|custom/,dropped=[];
const notices=JSON.parse(fs.readFileSync(new URL('icons.notices.json',import.meta.url),'utf8'));
for(const i of json('si/package/data/simple-icons.json')){if(skip.test(i.license?.type||'')){dropped.push(i.title);continue}
 // a licence of its own asks to say where the icon is from, and MIT and BSD for the notice too: the lines as read at that source
 const own=i.license&&i.license.type!='CC0-1.0';
 add({s:i.slug,t:i.title,h:i.hex,b:`<path d="${read(`si/package/icons/${i.slug}.svg`).match(/ d="([^"]+)"/)[1]}"/>`,v:24,l:i.license?.type,from:'si',u:own?i.source:undefined,c:notices[i.slug]},i.title,i.slug)}
// same brand under another name in a later set, or a mark that only works in full colour
const twin=new Set('cassandra couchdb chrome css3 ember envoy intellij jaegertracing nats rails rollup solidjs vitejs cypressio argocd godot fish powerbi eclipse grpc maven openapi hadoop codepen devicon norg npss rect embeddedc azureopenai cordova bevyengine bash googleappscript colab inertiajs mistral rstudio spyder stenciljs webcomponents wandb vertx openshift rxjs vlang plausible cogvideo cogview lobehub lobot'.split(' '));
for(const f of fs.readdirSync(`${B}/lobe/package/icons`).sort().filter(f=>!f.includes('-')&&!twin.has(f.slice(0,-4)))){const s=f.slice(0,-4),svg=read(`lobe/package/icons/${f}`),t=svg.match(/<title>(.*?)<\/title>/)?.[1]||s;let h='';for(const c of ['color','brand-color'])try{h||=main(read(`lobe/package/icons/${s}-${c}.svg`))}catch{}
 const vb=svg.match(/viewBox="0 0 (\S+) /)?.[1]||24;add({s,t,h,b:`<g fill-rule="evenodd">${inner(svg)}</g>`,v:+vb,l:'MIT',from:'lobe'},s,t)}
const plain=json('ic-devicon-plain/package/icons.json'),col=json('ic-devicon/package/icons.json').icons,logos=json('ic-logos/package/icons.json');
const nice={vscode:'VS Code',microsoftsqlserver:'SQL Server',amazonwebservices:'AWS',grafanaloki:'Loki',powershell:'PowerShell',vuejs:'Vue.js',csharp:'C#',fsharp:'F#',visualstudio:'Visual Studio'};
for(const [s,i] of Object.entries(plain.icons).filter(([s])=>!s.includes('wordmark')&&!twin.has(s)))add({s,t:nice[s]||s[0].toUpperCase()+s.slice(1),h:main(col[s]?.body||''),b:i.body,v:128,l:'MIT',from:'devicon'},s,nice[s]||s);
// hand picked from a coloured set: only marks that still read as one flat shape
for(const [s,k,t,h] of [['parcel','parcel-icon','Parcel','E7B87A'],['valkey','valkey-icon','Valkey','6983FF'],['typesense','typesense-icon','Typesense','1035BC'],['weaviate','weaviate-icon','Weaviate','35A24B']]){const i=logos.icons[k];add({s,t,h,b:i.body.replace(/fill="(?!none)[^"]*"/g,'fill="currentColor"'),v:[i.width||logos.width||256,i.height||logos.height||256],l:'CC0-1.0',from:'logos'},s,t)}
add({s:'sass',t:'Sass',h:'CC6699',b:col.sass.body.replace(/fill="(?!none)[^"]*"/g,'fill="currentColor"'),v:128,l:'MIT',from:'devicon'},'sass');
// the plain Vue mark is two outlines of one V; use the two-part one so it reads when small
Object.assign(out.find(i=>i.s=='vuejs'),{b:'<path d="m0 0l128 220.8L256 0h-51.2L128 132.48L50.56 0z"/><path opacity=".45" d="M50.56 0L128 133.12L204.8 0h-47.36L128 51.2L97.92 0z"/>',v:[256,221],l:'CC0-1.0',from:'logos'});
// docs/brands.md: their owners do not allow this use. Cut from the finished list, or a later set fills a name again
// (the 'nice' name AWS above keeps devicon's amazonwebservices out in the same way)
const banned=new Set(('aws bedrock nova kiro dynamodb slack mysql mysqlworkbench sqldeveloper virtualbox java '+
 'dotnet dotnetcore blazor nuget typescript azure azureai bing copilot azuredatafactory azuredevops azurelogicapps azuresqldatabase cosmosdb csharp entityframeworkcore hyperv '+
 'plsql microsoftentraid microsoftgraph microsoftsqlserver msbuild msdos playwright powershell visualbasic visualstudio vscode githubcodespaces '+
 'adobe adobefirefly behance aftereffects dreamweaver illustrator photoshop premierepro xd linkedin salesforce lwc heroku openai openaigym codex dalle sora').split(' '));
const all=out.length;for(let i=out.length;i--;)if(banned.has(out[i].s))out.splice(i,1);
assert.equal(all-out.length,banned.size,'a banned icon is not in the sets');
assert(Object.keys(notices).every(s=>out.find(i=>i.s==s)?.u),'a notice for an icon that is not there');
const ids={cassandra:'apachecassandra',couchdb:'apachecouchdb',mosquitto:'eclipsemosquitto',sinatra:'rubysinatra',sonarqube:'sonarqubeserver',loki:'grafanaloki',vuedotjs:'vuejs',uvicorn:'python',minikube:'kubernetes',graalvm:'openjdk',linode:'akamai'};
const by=new Map(out.map(i=>[i.s,i])),want=fs.readFileSync(new URL('icons.want.txt',import.meta.url),'utf8').trim().split(/\s+/),miss=[],common=[];
for(const w of want){const i=by.get(ids[w]||w);i?common.includes(i.s)||common.push(i.s):miss.push(w)}
assert(by.get('nextdotjs')&&by.get('claude').h&&out.length>3500&&new Set(out.map(i=>i.s)).size==out.length);
// the page puts the bodies in with {@html}: nothing that runs or loads
const unsafe=/<script|[\s"'\/]on[a-z]+\s*=|href\s*=|url\((?!\s*['"]?#)|@import|src\s*=|<foreignObject/i;
for(const i of out)assert(!unsafe.test(i.b),`unsafe body: ${i.from} ${i.s}`);
fs.writeFileSync(OUT,JSON.stringify({icons:out,common}));
const n=k=>out.filter(i=>i.from==k).length;console.log({total:out.length,si:n('si'),lobe:n('lobe'),devicon:n('devicon'),logos:n('logos'),nohex:out.filter(i=>!i.h).length,common:common.length,MB:(fs.statSync(OUT).size/1e6).toFixed(1)});console.log('miss',miss.join(' '));console.log('dropped by licence and not refilled:',dropped.filter(t=>!seen.has(norm(t))).join(', '));
