const $ = id => document.getElementById(id);
const strings = {
  en: {
    title:'Live monitor', value:'Scaled value', last:'Last good reading', samples:'Read attempts',
    trend:'Trend · recent samples', gap:'Gaps indicate failed reads', foot:'Local time · CSV timestamps are Unix milliseconds. Stop logging with Ctrl+C in the terminal. Monitoring only.',
    demo:'Simulator · °C', plc:'TCP reader', ok:'Receiving', failed:'Read failed · retrying', lost:'Monitor unavailable', stale:'Data delayed', wait:'Waiting',
    errors:'Failed', age:'seconds ago', file:'Local CSV', span:'Min / Max'
  },
  ko: {
    title:'실시간 모니터링', value:'환산값', last:'마지막 정상 수신', samples:'읽기 시도',
    trend:'실시간 추이 · 최근 표본 수', gap:'읽기 실패 구간은 선을 끊어 표시합니다', foot:'화면은 PC 현지 시각, CSV는 유닉스 밀리초입니다. 터미널에서 Ctrl+C를 누르면 기록이 종료됩니다. 모니터링 전용입니다.',
    demo:'시뮬레이터 · °C', plc:'TCP 읽기', ok:'수신 중', failed:'읽기 실패 · 재시도 중', lost:'모니터 연결 끊김', stale:'데이터 지연', wait:'수신 대기',
    errors:'실패', age:'초 전', file:'로컬 CSV', span:'최솟값 / 최댓값'
  }
};
let lang = navigator.language.startsWith('ko') ? 'ko' : 'en';
let state, lost = false;
const fmt = n => Number(n.toPrecision(7)).toString();
const clock = t => new Date(t).toTimeString().slice(0,8);
function chart(rows) {
  const canvas = $('chart');
  const width = canvas.clientWidth, height = canvas.clientHeight;
  const ratio = window.devicePixelRatio || 1;
  canvas.width = width * ratio;
  canvas.height = height * ratio;
  const ctx = canvas.getContext('2d');
  ctx.scale(ratio, ratio);
  const vals = rows.filter(r => r[1] !== null).map(r => r[1]);
  $('range').textContent = '';
  if (!vals.length) return;
  const lo = Math.min(...vals), hi = Math.max(...vals);
  $('range').textContent = strings[lang].span + '   ' + fmt(lo) + ' / ' + fmt(hi);
  const left = Math.min(108, width * 0.32), right = width - 8;
  const first = rows[0][0], end = rows.at(-1)[0];
  const x = t => left + (right - left) * (t-first) / Math.max(1,end-first);
  const wide = !Number.isFinite(hi-lo);
  const ratioY = v => wide ? (hi/2-v/2)/(hi/2-lo/2) : (hi-v)/(hi-lo);
  const y = v => 12 + (height-46) * (hi===lo ? 0.5 : ratioY(v));
  ctx.font = '12px system-ui';
  ctx.fillStyle = '#496371';
  for (let i=0; i<=4; i++) {
    const yy = 12 + i * (height-46)/4;
    ctx.fillStyle = '#deeaeb';
    ctx.fillRect(left,yy,right-left,1);
    ctx.fillStyle = '#496371';
    if (hi!==lo || i===2) ctx.fillText(fmt(hi*(1-i/4)+lo*i/4),0,yy+4,left-5);
  }
  ctx.fillText(clock(first),left,height-5);
  if (end!==first) ctx.fillText(clock(end),right-52,height-5);
  ctx.strokeStyle = ctx.fillStyle = '#008677';
  ctx.lineWidth = 2;
  let prev;
  for (const [t,v] of rows) {
    if (v===null) {prev = undefined; continue;}
    if (prev) {
      ctx.beginPath(); ctx.moveTo(...prev); ctx.lineTo(x(t),y(v)); ctx.stroke();
    }
    ctx.beginPath(); ctx.arc(x(t),y(v), t===end ? 4 : 1.8,0,2*Math.PI); ctx.fill();
    prev = [x(t),y(v)];
  }
}
function render() {
  const t = strings[lang];
  const points = state?.points || [], last = points.at(-1);
  const good = points.findLast(row => row[1] !== null);
  const status = lost ? 'lost' : !last ? 'wait' : last[1]===null ? 'failed' :
    Date.now()-last[0] > state.info.ms*2+2000 ? 'stale' : 'ok';
  $('status').textContent = t[status];
  $('status').className = status;
  $('value').textContent = status==='ok' ? fmt(last[1]) : '—';
  $('raw').textContent = status==='ok' ? 'RAW  ' + fmt(last[2]) : '';
  $('last').textContent = good ? clock(good[0]) : '—';
  $('age').textContent = good ? Math.max(0,Math.floor((Date.now()-good[0])/1000))+' '+t.age : '';
  if (!state) return;
  const s = state.info;
  $('count').textContent = state.sequence;
  $('errors').textContent = t.errors + '  ' + state.errors;
  $('file').textContent = t.file + ' · logs/' + s.file;
  $('config').textContent = [s.demo?t.demo:t.plc,'Unit '+s.unit,'FC0'+s.fc,'@'+s.address,s.kind+' '+s.order,'× '+s.scale+' + ('+s.offset+')',s.ms+' ms'].join('   ·   ');
  chart(points.slice(-Number($('window').value)));
}
function translate() {
  document.documentElement.lang=lang;
  $('lang').textContent=lang==='ko'?'English':'한국어';
  document.querySelectorAll('[data-i]').forEach(node => { node.textContent=strings[lang][node.dataset.i]; });
  render();
}
async function poll() {
  try {
    const r=await fetch('/samples',{cache:'no-store',signal:AbortSignal.timeout(3000)});
    if (!r.ok) throw Error();
    state=await r.json();
    lost=false;
  } catch { lost=true; }
  render();
  setTimeout(poll,500);
}
$('lang').onclick=()=>{lang=lang==='ko'?'en':'ko';translate();};
$('window').onchange=render;
window.addEventListener('resize',render);
translate();
poll();
