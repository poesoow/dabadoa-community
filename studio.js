'use strict';
const $ = id => document.getElementById(id);
const text = {
  ko: {
    title:'PLC 모니터', edit:'연결 및 태그', view:'실시간 차트', stop:'수집 중지', start:'수집 시작',
    connection:'PLC 연결', demo:'예제 4개 불러오기', source:'연결 대상', sim:'내장 가상 PLC',
    port:'포트', period:'수집 주기 (ms)', tags:'태그 목록', add:'+ 태그 추가', remove:'삭제',
    addressNote:'통신 주소는 0부터 시작합니다. FLOAT32는 연속된 두 워드를 읽습니다. 설정을 바꾸려면 먼저 수집을 중지하세요.',
    hintDemo:'가상 PLC 주소 0은 온도, 1은 압력, 2~3은 실수 온도, 4는 부호 예제입니다. 외부 장비에 연결하지 않습니다.',
    hintTcp:'허가된 사설 IPv4 장비 또는 127.0.0.1만 지정하세요. 주소와 주기를 장비 설명서에서 확인하세요. 읽기만 지원합니다.',
    remember:'이 브라우저에 설정 기억하기', name:'태그 이름', suffix:'단위', fc:'기능', address:'주소', kind:'데이터형',
    order:'순서', scale:'스케일', offset:'오프셋', trend:'태그별 추이', actual:'실제 값', relative:'태그별 범위 (%)',
    note:'카드를 눌러 선을 숨기거나 다시 표시하세요. 읽기에 실패한 구간은 선이 끊깁니다. 시간은 PC 기준입니다.',
    relNote:'각 태그의 표시 구간 최솟값을 0%, 최댓값을 100%로 표시합니다. 일정한 값은 50%에 표시합니다.',
    footer:'이 PC에서만 실행됩니다. 브라우저를 닫아도 수집은 계속됩니다. 제어·안전 판단용으로 사용하지 마세요.',
    pending:'연결 중', idle:'대기 중', good:'정상 수신', partial:'일부 태그 오류', failed:'통신 또는 태그 오류', stale:'수신 지연',
    stopping:'중지 중', stopped:'수집 중지됨', lost:'모니터 연결 끊김', empty:'태그를 등록하고 수집을 시작하세요.',
    noData:'표시할 데이터가 없습니다.', log:'CSV 저장 오류 · 수집 중단', duplicate:'태그 이름이 중복됩니다.',
    ip:'PLC의 사설 IPv4 또는 127.0.0.1과 포트를 확인하세요.', label:'태그 이름과 단위를 확인하세요. = + - @로 시작할 수 없습니다.',
    invalid:'주소, 주기, 데이터형과 입력 범위를 확인하세요.', busy:'이미 수집 중입니다.', file:'자동 저장',
    history:'마지막 수집', cycles:'주기', failures:'실패·건너뜀', connectionError:'재연결 중', exception:'PLC 예외', skipped:'건너뜀',
    raw:'해석값', last:'최근 정상', storage:'이 브라우저에 설정을 저장할 수 없습니다.', reset:'현재 설정을 가상 PLC 예제로 바꿀까요?',
    authorized:'지정한 PLC에서 읽기 전용 수집을 시작할까요?', hidden:'표시할 태그를 선택하세요.', bad:'해석 오류',
    saved:'설정을 기억하면 이 PC의 브라우저에 장비 주소와 태그가 저장됩니다.'
  },
  en: {
    title:'PLC monitor',edit:'Connection & tags',view:'Live chart',stop:'Stop',start:'Start logging',
    connection:'PLC connection', demo:'Load 4 examples',source:'Source',sim:'Built-in simulator',port:'Port',period:'Interval (ms)',
    tags:'Tags',add:'+ Add tag',remove:'Remove',addressNote:'Addresses start at zero. FLOAT32 uses two consecutive words. Stop logging before editing.',
    hintDemo:'Simulated registers: 0 temperature, 1 pressure, 2–3 float temperature, 4 signed value. No external device connection.',
    hintTcp:'Use an authorized private IPv4 device or 127.0.0.1. Check the device map and polling interval. Read only.',
    remember:'Remember settings in this browser',name:'Tag name',suffix:'Unit',fc:'Function',address:'Address',kind:'Type',order:'Order',scale:'Scale',offset:'Offset',
    trend:'Tag trends',actual:'Actual values',relative:'Per-tag range (%)',
    note:'Click a card to toggle its line. Failed reads leave gaps. Times use the PC clock.',
    relNote:'Each series uses its visible minimum as 0% and maximum as 100%. Constant values appear at 50%.',
    footer:'Local only. Logging continues after the browser closes. Never use for control or safety decisions.',
    pending:'Connecting',idle:'Ready',good:'Receiving',partial:'Some tags failed',failed:'Read error',stale:'Delayed',
    stopping:'Stopping',stopped:'Stopped',lost:'Monitor unavailable',empty:'Set up tags and start logging.',noData:'No data to display.',
    log:'CSV error · logging stopped',duplicate:'Use unique tag names.',ip:'Check the private IPv4 address or 127.0.0.1 and port.',
    label:'Check name and unit. Do not start with = + - @.',invalid:'Check the address, interval, type and value ranges.',
    busy:'Already running.',file:'Auto-save',history:'Last session',cycles:'Cycles',failures:'Failed or skipped',
    connectionError:'Reconnecting',exception:'PLC exception',skipped:'Skipped',raw:'Decoded',last:'Last good',storage:'Unable to store settings in this browser.',
    reset:'Replace the current settings with the simulator examples?',authorized:'Start read-only polling on the specified PLC?',
    hidden:'Select a tag to show its line.',bad:'Decode error',saved:'Remembering saves the endpoint and tag map in this browser.'
  }
};
let lang = navigator.language.startsWith('ko') ? 'ko' : 'en';
const t = key => text[lang][key];
const palette = ['#007967','#cb5313','#4656b3','#a33980','#3374ae','#867612','#8b463e','#006980','#7b46b7','#047032','#b63047','#436183','#5c7128','#9d5c12','#675780','#45545c'];
const columns = ['name','suffix','fc','address','kind','order','scale','offset'];
const key = 'dabadoa.studio.v1';
const defaults = () => ({
  mode:'demo',ip:'127.0.0.1',port:1502,unit:1,ms:1000,
  tags:[
    {name:'Temp A',suffix:'°C',fc:3,address:0,kind:'uint16',order:'AB',scale:0.1,offset:0},
    {name:'Pressure',suffix:'bar',fc:4,address:1,kind:'uint16',order:'AB',scale:0.01,offset:0},
    {name:'Temp B',suffix:'°C',fc:3,address:2,kind:'float32',order:'ABCD',scale:1,offset:0},
    {name:'Signed',suffix:'',fc:4,address:4,kind:'int16',order:'AB',scale:1,offset:0}
  ]
});
let state, offline=false, pending=false, cursor=null, latestRequest=0;
const muted = new Set();
const node = (kind, content='') => {
  const element = document.createElement(kind);
  element.textContent = content;
  return element;
};
const fmt = (n, unit = '') => {
  if (/^(?:°[CF]|℃|℉)$/i.test(unit.trim())) {
    return n.toFixed(1).replace(/^-0\.0$/, '0.0');
  }
  return Number(n.toPrecision(8)).toString();
};
const clock = ms => new Date(ms).toTimeString().slice(0,8);
function showError(message='') {
  $('alert').textContent = message;
  $('alert').hidden = !message;
  if(message) $('alert').scrollIntoView({block:'nearest'});
}
function tab(view) {
  $('form').hidden=view;
  $('dashboard').hidden=!view;
  $('edit').classList.toggle('selected',!view);
  $('view').classList.toggle('selected',view);
  if (view) render();
}
function source() {
  const demo = $('mode').value==='demo';
  $('ip').disabled = $('port').disabled = demo;
  $('ip').parentElement.hidden = $('port').parentElement.hidden = demo;
  $('hint').textContent = t(demo?'hintDemo':'hintTcp');
}
function count() {
  const n=$('rows').children.length;
  $('total').textContent=n+' / 16';
  $('add').disabled=n>=16;
  document.querySelectorAll('.remove').forEach(btn=>{btn.disabled=n===1;});
}
function add(tag) {
  if ($('rows').children.length>=16) return;
  const row=node('div');
  row.className='tag';
  const fields={};
  for(const name of columns) {
    const label=node('label');
    const span=node('span',t(name));
    span.dataset.i=name;
    const choices={kind:['uint16','int16','float32'],fc:[3,4],order:[]}[name];
    const input=node(choices?'select':'input');
    fields[name]=input;
    input.name=name;
    input.required=name!=='suffix';
    if (choices) {
      for (const x of choices) input.add(new Option(name==='fc'?'FC0'+x:x,x));
    } else if (name==='name'||name==='suffix') input.maxLength=32;
    else {
      input.type='number';
      input.step=name==='address'?'1':'any';
      if (name==='address') input.min=0;
    }
    input.value=tag[name];
    label.append(span,input);
    row.append(label);
  }
  function order() {
    const float=fields.kind.value==='float32';
    fields.address.max=float?65534:65535;
    const options=float?['ABCD','BADC','CDAB','DCBA']:['AB','BA'];
    const old=fields.order.value;
    fields.order.replaceChildren(...options.map(x=>new Option(x,x)));
    if(options.includes(old)) fields.order.value=old;
  }
  fields.kind.onchange=order;
  order();
  fields.order.value=tag.order;
  const remove=node('button',t('remove'));
  remove.dataset.i='remove';
  remove.className='remove';
  remove.type='button';
  remove.onclick=()=>{row.remove();count();};
  row.append(remove);
  $('rows').append(row);
  count();
}
function load(c) {
  for(const k of ['mode','ip','port','unit','ms']) $(k).value=c[k];
  if(c.mode==='demo') { $('ip').value='127.0.0.1'; $('port').value=1502; }
  $('rows').replaceChildren();
  c.tags.forEach(add);
  source();
}
function config() {
  const tags=Array.from($('rows').children,row=>Object.fromEntries(columns.map(k=>{
    const value=row.querySelector('[name='+k+']').value.trim();
    return [k,['fc','address','scale','offset'].includes(k)?Number(value):value];
  })));
  return {mode:$('mode').value,ip:$('ip').value.trim(),port:Number($('port').value),unit:Number($('unit').value),ms:Number($('ms').value),tags};
}
function lock(){
  const running=state?.running;
  $('fields').disabled=pending||running;
  $('start').disabled=pending||!state||offline;
  $('stop').hidden=!running;
  $('stop').disabled=pending||state?.stopping;
}
async function command(action,body) {
  if(pending)return;
  pending=true;lock();showError();
  try{
    const response=await fetch('/'+action,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body),signal:AbortSignal.timeout(6000)});
    const result=await response.json();
    if(!response.ok) {showError(t(result.error)||t('invalid'));return;}
    if(action==='start'){
      try{
        if($('remember').checked) localStorage.setItem(key,JSON.stringify(body));
        else localStorage.removeItem(key);
      }catch{showError(t('storage'));}
      tab(true);window.scrollTo(0,0);
    }
  }catch{showError(t('lost'));}
  finally{await refresh(); pending=false;lock();}
}
$('form').onsubmit=event=>{
  event.preventDefault();
  const c=config();
  if(c.mode==='tcp'&&!confirm(t('authorized')+' '+c.ip+':'+c.port))return;
  command('start',c);
};
$('stop').onclick=()=>command('stop',{});
$('mode').onchange=source;
$('edit').onclick=()=>tab(false);
$('view').onclick=()=>tab(true);
$('demo').onclick=()=>{if(confirm(t('reset'))){load(defaults());showError();}};
$('remember').onchange=()=>{
  if(!$('remember').checked){try{localStorage.removeItem(key);}catch{showError(t('storage'));}}
};
$('add').onclick=()=>{
  const existing=config().tags.map(tag=>tag.name.toLowerCase());
  let id=1;
  while(existing.includes('tag '+id))id++;
  add({...defaults().tags[0],name:'Tag '+id,scale:1,suffix:''});
  $('rows').lastChild.querySelector('input').select();
};

function dot(i) {
  const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
  svg.setAttribute('viewBox','0 0 10 10');
  svg.setAttribute('class','dot');
  const circle=document.createElementNS(svg.namespaceURI,'circle');
  for(const [k,v] of Object.entries({cx:5,cy:5,r:5,fill:palette[i]}))circle.setAttribute(k,v);
  svg.append(circle);
  return svg;
}
function cards(tags) {
  $('cards').replaceChildren(...tags.map((tag,i)=>{
    const btn=node('button');
    btn.className='card';
    const label=node('div');
    label.className='name';
    label.append(dot(i),tag.name);
    btn.append(label,node('b'),node('span',' '+tag.suffix),node('small'),node('small'));
    btn.onclick=()=>{if(muted.has(i))muted.delete(i);else muted.add(i);render();};
    return btn;
  }));
}
function render(){
  const history=state?.history||[],last=history.at(-1), c=state?.config;
  const bad=last?.filter(r=>r[3]!=='ok').length||0;
  const stale=last && Date.now()-last.at(-1)[0]>2*c.ms+3000;
  const status=offline?'lost':state?.loggingError?'log':state?.stopping?'stopping':!state?.running?(c?'stopped':'idle'):
    !last?'pending':stale?'stale':bad?(bad===last.length?'failed':'partial'):'good';
  $('status').textContent=t(status);
  $('status').className=status==='good'?'good':['failed','partial','stale','lost','log'].includes(status)?'warn':'';
  if($('dashboard').hidden)return;
  if(!c){$('blank').textContent=t('empty');return;}
  $('meta').textContent=[c.mode==='demo'?t('sim'):c.ip+':'+c.port,'Unit '+c.unit,c.ms+' ms'].join(' · ');
  $('stats').textContent=t('cycles')+' '+state.cycles+'   /   '+t('failures')+' '+state.failures;
  $('file').textContent=t('file')+' · logs/'+state.file;
  c.tags.forEach((tag,i)=>{
    const btn=$('cards').children[i], row=last?.[i];
    btn.setAttribute('aria-pressed',!muted.has(i));
    const good=history.findLast(h=>h[i][3]==='ok')?.[i];
    const valid=row?.[3]==='ok'&&!offline&&!stale&&state.running;
    btn.children[1].textContent=valid?fmt(row[1],tag.suffix):'—';
    const fault={connection:'connectionError',invalid:'bad',skipped:'skipped',exception:'exception'}[row?.[3]];
    btn.children[3].textContent='FC0'+tag.fc+' @'+tag.address+' · '+(valid?t('raw')+' '+fmt(row[2],tag.scale===1 && tag.offset===0 ? tag.suffix : ""):t(fault||status));
    btn.children[3].className=fault?'fault':'';
    btn.children[4].textContent=t('last')+' '+(good?clock(good[0]):'—');
  });
  draw();
}
function draw(){
  if(!state?.config||$('dashboard').hidden)return;
  const rows=state.history.slice(-Number($('size').value));
  const relative=$('axis').value==='relative';
  $('caption').replaceChildren();
  $('note').textContent=t('note')+(relative?' '+t('relNote'):'');
  const canvas=$('chart'), ctx=canvas.getContext('2d');
  const w=canvas.clientWidth,h=canvas.clientHeight,dpr=window.devicePixelRatio||1;
  canvas.width=w*dpr;canvas.height=h*dpr;ctx.scale(dpr,dpr);
  const lines=[];
  state.config.tags.forEach((tag,i)=>{
    if(muted.has(i))return;
    const values=rows.map(r=>r[i][1]).filter(v=>v!==null);
    if(values.length)lines.push({i,tag,min:Math.min(...values),max:Math.max(...values)});
  });
  $('blank').textContent=lines.length?'':t(muted.size===state.config.tags.length?'hidden':'noData');
  if(!lines.length)return;
  const left=w<500?65:100, right=w-9, top=18, bottom=h-32;
  const begin=rows[0][0][0], end=rows.at(-1).at(-1)[0];
  const x=time=>left+(right-left)*(time-begin)/Math.max(1,end-begin);
  const lo=Math.min(...lines.map(l=>l.min)),hi=Math.max(...lines.map(l=>l.max));
  ctx.font='12px system-ui';
  for(let k=0;k<=4;k++){
    const y=top+(bottom-top)*k/4;
    ctx.fillStyle='#dee8ec';ctx.fillRect(left,y,right-left,1);ctx.fillStyle='#456170';
    if(relative||hi!==lo||k===2)ctx.fillText(relative?100-k*25+'%':fmt(hi*(1-k/4)+lo*k/4),0,y+4,left-7);
  }
  ctx.fillText(clock(begin),left,h-6);
  if(begin!==end)ctx.fillText(clock(end),right-50,h-6);
  let index=rows.length-1;
  if(cursor!==null){
    index=rows.reduce((best,r,j)=>Math.abs(x(r[0][0])-cursor)<Math.abs(x(rows[best][0][0])-cursor)?j:best,0);
    ctx.fillStyle='#748895';ctx.fillRect(x(rows[index][0][0]),top,1,bottom-top);
  }
  $('caption').append(node('b',clock(rows[index][0][0])));
  for(const {i,tag,min,max} of lines){
    const a=relative?min:lo,b=relative?max:hi;
    const y=v=>top+(bottom-top)*(a===b?0.5:Number.isFinite(b-a)?(b-v)/(b-a):(b/2-v/2)/(b/2-a/2));
    ctx.fillStyle=ctx.strokeStyle=palette[i];ctx.lineWidth=2.2;
    let prev;
    rows.forEach((r,j)=>{
      const [time,value]=r[i];
      if(value===null){prev=null;return;}
      const current=[x(time),y(value)];
      if(prev){ctx.beginPath();ctx.moveTo(...prev);ctx.lineTo(...current);ctx.stroke();}
      ctx.beginPath();ctx.arc(...current,j===index?4:1.2,0,Math.PI*2);ctx.fill();
      prev=current;
    });
    const legend=node('span'), value=rows[index][i][1];
    legend.append(dot(i),tag.name+' '+(value===null?'—':fmt(value,tag.suffix)+' '+tag.suffix));
    $('caption').append(legend);
  }
}
$('chart').onpointermove=e=>{cursor=e.offsetX;draw();};
$('chart').onpointerleave=()=>{cursor=null;draw();};
$('size').onchange=$('axis').onchange=draw;
window.addEventListener('resize',draw);
function translate(){
  document.documentElement.lang=lang;
  $('lang').textContent=lang==='ko'?'English':'한국어';
  document.querySelectorAll('[data-i]').forEach(n=>{n.textContent=t(n.dataset.i);});
  $('remember').title=t('saved');
  source();render();
}
$('lang').onclick=()=>{lang=lang==='ko'?'en':'ko';translate();};
async function refresh(){
  const ticket=++latestRequest;
  try{
    const response=await fetch('/state',{cache:'no-store',signal:AbortSignal.timeout(4500)});
    if(!response.ok)throw Error();
    const data=await response.json();
    if(ticket!==latestRequest)return;
    const first=!state,newRun=data.file!==state?.file;
    state=data;offline=false;
    if(newRun&&data.config){
      muted.clear();cards(data.config.tags);load(data.config);
      if(first&&data.running)tab(true);
    }
  }catch{if(ticket!==latestRequest)return;offline=true;}
  lock();render();
}
async function poll(){
  if(!pending)await refresh();
  setTimeout(poll,document.hidden?3000:750);
}
load(defaults());
try{
  const saved=localStorage.getItem(key);
  if(saved){load(JSON.parse(saved));$('remember').checked=true;}
}catch{load(defaults());}
tab(false);translate();poll();
