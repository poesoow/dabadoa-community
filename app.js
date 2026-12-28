const el = id => document.getElementById(id);
const labels = {
  ko: {
    title:'Modbus 레지스터 변환기', intro:'레지스터 값을 주소 순서대로 입력하세요. 10진수 253과 16진수 0x00FD는 같은 값입니다.',
    type:'데이터형',order:'바이트 순서',first:'첫 번째 워드',second:'두 번째 워드',scale:'스케일',offset:'오프셋',
    result:'변환 결과',save:'결과 CSV 저장',tip:'계산식은 해석한 값 × 스케일 + 오프셋입니다. 단위와 순서는 장비 매뉴얼에서 확인하세요. 예제의 온도는 °C, 압력은 bar를 가정합니다.',
    local:'로컬 계산 전용 · 장비 연결 및 서버 전송 없음 · 설비 제어 또는 안전 판단용으로 사용하지 마세요.',
    samples:['온도 25.3°C','압력 6.25 bar','오프셋 0°C','부호 −1','FLOAT32 25.5'],
    word:'0~65535 또는 0x0000~0xFFFF를 입력하세요.',number:'배율과 오프셋에 유효한 숫자를 입력하세요.',range:'값의 범위 또는 워드 순서를 확인하세요.'
  },
  en: {
    title:'Modbus register decoder',intro:'Enter words in ascending address order. Decimal 253 and hexadecimal 0x00FD represent the same value.',
    type:'Data type',order:'Byte order',first:'First word',second:'Second word',scale:'Scale',offset:'Offset',
    result:'Scaled value',save:'Save result as CSV',tip:'Decoded value × scale + offset. Check the device manual for units and byte order. The temperature and pressure examples assume °C and bar.',
    local:'Local calculation only. No device connection or upload. Do not use for control or safety decisions.',
    samples:['Temperature 25.3°C','Pressure 6.25 bar','Offset 0°C','Signed −1','FLOAT32 25.5'],
    word:'Enter 0–65535 or 0x0000–0xFFFF.',number:'Enter numeric scale and offset.',range:'Check the range and word order.'
  }
};
const samples = [
  ['uint16','AB','253','','0.1','0'],['uint16','AB','625','','0.01','0'],
  ['uint16','AB','500','','0.1','-50'],['int16','AB','0xFFFF','','1','0'],
  ['float32','ABCD','0x41CC','0x0000','1','0']
];
const ids = ['type','order','first','second','scale','offset'];
let lang = navigator.language.startsWith('ko') ? 'ko' : 'en';
function orders() {
  const float = el('type').value === 'float32';
  el('second').disabled = !float;
  if (!float) el('second').value = '';
  const options = float ? ['ABCD','BADC','CDAB','DCBA'] : ['AB','BA'];
  el('order').replaceChildren(...options.map(x => new Option(x,x)));
}
function calculate() {
  const fields = ids.map(id => el(id).value);
  try {
    const {raw,value} = decode(...fields);
    el('result').textContent = String(value);
    el('formula').textContent = raw + ' × ' + fields[4] + ' + (' + fields[5] + ')';
    el('save').disabled = false;
    return 'record,raw,value\r\n1,' + raw + ',' + value + '\r\n';
  } catch (error) {
    el('result').textContent = '—';
    el('formula').textContent = labels[lang][error.message] || labels[lang].range;
    el('save').disabled = true;
  }
}
function applySample(index) {
  el('type').value = samples[index][0];
  orders();
  ids.forEach((id,i) => {el(id).value = samples[index][i];});
  calculate();
}
function translate() {
  document.documentElement.lang = lang;
  el('language').textContent = lang === 'ko' ? 'English' : '한국어';
  document.querySelectorAll('[data-label]').forEach(node => {node.textContent = labels[lang][node.dataset.label];});
  el('samples').replaceChildren(...labels[lang].samples.map((text,i) => {
    const button = document.createElement('button');
    button.textContent = text;
    button.onclick = () => applySample(i);
    return button;
  }));
  calculate();
}
el('language').onclick = () => {lang = lang === 'ko' ? 'en' : 'ko'; translate();};
ids.forEach(id => {el(id).oninput = () => {if (id === 'type') orders(); calculate();};});
el('save').onclick = () => {
  const csv = calculate();
  if (!csv) return;
  const link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob([csv],{type:'text/csv'}));
  link.download = 'dabadoa-result.csv';
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href),1000);
};
applySample(0);
translate();
