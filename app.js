'use strict';
const $=selector=>document.querySelector(selector);
const engines={
 google:['Google','https://www.google.com/search?q=','#3476df'],
 bing:['Bing','https://www.bing.com/search?q=','#008684'],
 duckduckgo:['DuckDuckGo','https://duckduckgo.com/?q=','#cd4628'],
 brave:['Brave','https://search.brave.com/search?q=','#ec591f']
};
const config=window.TAURUS;
const api=config.api.replace(/\/+$/,'');
let user=null,engine='google',auth,sdk,sequence=0;
const section=$('section'), info=$('#info'), input=$('input');
function say(message){
 $('#note').textContent=message;
 $('dialog').showModal();
}
$('#close').onclick=()=>$('dialog').close();
$('#help').onclick=()=>say('Choose an engine, type a query and press Enter. Guest searches open the selected site in this tab. With Firebase sign-in and the Rust server configured, Taurus shows results here through SerpApi. Queries are shared with the search service. Result links open the original websites.');
function clock(){
 $('#time').textContent=new Date().toLocaleTimeString([],{hour:'2-digit',minute:'2-digit'});
}
clock();setInterval(clock,10000);
function theme(dark){
 document.body.classList.toggle('dark',dark);
 $('#theme').textContent=dark?'☀':'☾';
}
try{theme(localStorage.taurusTheme==='dark')}catch{}
$('#theme').onclick=()=>{
 theme(!document.body.classList.contains('dark'));
 try{localStorage.taurusTheme=document.body.classList.contains('dark')?'dark':'light'}catch{}
};
function reset(){
 sequence++;
 section.replaceChildren();
 document.body.classList.remove('results');
 info.textContent=user&&api?'Results appear in Taurus':'Search opens on '+engines[engine][0];
}
function select(key){
 engine=key;
 for(const button of $('nav').children)button.setAttribute('aria-pressed',String(button.dataset.key===key));
 try{localStorage.taurusEngine=key}catch{}
 if(document.body.classList.contains('results')&&input.value.trim())$('form').requestSubmit();
 else reset();
}
for(const [key,[name,,color]] of Object.entries(engines)){
 const button=document.createElement('button'), icon=document.createElement('b');
 button.dataset.key=key;
 icon.style.setProperty('--brand',color);
 icon.textContent=name[0];
 icon.setAttribute('aria-hidden','true');
 button.append(icon,name);
 button.onclick=()=>select(key);
 $('nav').append(button);
}
try{if(Object.hasOwn(engines,localStorage.taurusEngine))engine=localStorage.taurusEngine}catch{}
select(engine);
function add(parent,tag,text){
 const element=document.createElement(tag);
 element.textContent=text;
 parent.append(element);
 return element;
}
$('form').onsubmit=async event=>{
 event.preventDefault();
 const q=input.value.trim();
 if(!q){input.focus();return}
 const [name,url]=engines[engine],direct=url+encodeURIComponent(q);
 if(!user||!api){location.assign(direct);return}
 const id=++sequence;
 document.body.classList.add('results');
 section.replaceChildren();
 info.textContent='Searching '+name+'…';
 try{
  const body=JSON.stringify({engine,q});
  const token=await user.getIdToken();
  if(id!==sequence)return;
  const response=await fetch(api+'/search',{method:'POST',body,headers:{Authorization:'Bearer '+token,'Content-Type':'application/json'},signal:AbortSignal.timeout(45000),redirect:'error'});
  if(!response.ok)throw response.status;
  const rows=await response.json();
  if(id!==sequence)return;
  for(const row of rows){
   const link=new URL(row.url);
   if(!['https:','http:'].includes(link.protocol))continue;
   const item=add(section,'article','');
   add(item,'small',link.hostname);
   add(item,'a',row.title).href=link.href;
   add(item,'p',row.snippet);
  }
  info.textContent=section.childElementCount?'Results from '+name+' via SerpApi':'No web results found.';
  if(section.childElementCount)return;
 }catch(error){
  if(id!==sequence)return;
  info.textContent=({401:'Sign out and sign back in.',403:'A verified account is required.',429:'Too many searches. Try again in a minute.'})[error]||'Search service unavailable. Try again or search directly.';
 }
 add(add(section,'article',''),'a','Search on '+name+' ↗').href=direct;
};
$('#auth').onclick=async()=>{
 if(!auth)return say('To enable Google sign-in, connect a Firebase web app in docs/config.js. Guest search is available now.');
 try{
  if(user)await sdk.signOut(auth);
  else await sdk.signInWithPopup(auth,new sdk.GoogleAuthProvider());
 }catch(error){say('Sign-in could not finish. Check pop-ups and Firebase authorized domains. '+(error.code||''))}
};
async function start(){
 if(!config.firebase.apiKey)return;
 $('#auth').disabled=true;
 try{
  const base='https://www.gstatic.com/firebasejs/11.10.0/';
  const app=await import(base+'firebase-app.js');
  sdk=await import(base+'firebase-auth.js');
  auth=sdk.getAuth(app.initializeApp(config.firebase));
  sdk.onAuthStateChanged(auth,current=>{
   user=current;
   $('#auth').textContent=user?'Sign out':'Sign in';
   $('#auth').title=user?.email||'Sign in with Google';
   $('#auth').disabled=false;
   reset();
  });
 }catch{
  $('#auth').disabled=false;
  $('#auth').onclick=()=>say('Firebase did not load. Check your connection and web app settings.');
 }
}
start();
