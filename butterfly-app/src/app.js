// ============================================================
// 蝴蝶型计算 - 前端逻辑
// 与 Python/PyQt6 版功能对等:
//   - 14 个字段(沿边的输入框旋转,角度框置于顶点斜外侧)
//   - 透明背景 + 单位后缀(失焦显示 "100.000 m" / "45.00°")
//   - 滚轮缩放(以鼠标为锚点)、按住中键平移
//   - 单击两个顶点测距离 + 航向(0=北,90=东...)
//   - 推算前=单击编辑、推算后=双击编辑(防止误碰)
// ============================================================

const FIELD_LABELS = {
  edge41: '边41',  edge23: '边23',  edge43: '边43',  edge12: '边12',
  edge13_full: '边13全',
  angle1: '角1',  angle2: '角2',  angle3: '角3',  angle4: '角4',
  angleC: '中C',
  seg4C: '4C',  seg2C: '2C',  seg1C: '1C',  seg3C: '3C',
};
const FIELD_NAMES   = Object.keys(FIELD_LABELS);
const ANGLE_FIELDS  = new Set(['angle1','angle2','angle3','angle4','angleC']);
const VERTEX_NAMES  = ['1', '2', '3', '4', 'C'];

const inTauri = typeof window.__TAURI__ !== 'undefined';

// ============================================================
// 状态
// ============================================================
const state = {
  geometry: null,            // { w, x4, y4, x2, y2 }, 求解成功后填上
  values: {},                // { fieldName: '100' }  (raw 数字字符串)
  autoFilled: new Set(),     // 哪些字段是推算自动填的(蓝色显示)
  axisAligned: true,
  locked: false,             // false=单击编辑(求解前), true=双击编辑(求解后)
  view: { scale: 1, cx: 0, cy: 0 },  // scene 坐标在画布中心的 (cx, cy), scale = scene→pixel
  selectedStart: null,
  selectedEnd:   null,
  panLast: null,             // 中键拖动时记录上一次鼠标位置
};

// ============================================================
// DOM 引用
// ============================================================
const $clearBtn   = document.getElementById('clear-btn');
const $axisCheck  = document.getElementById('axis-check');
const $tip        = document.getElementById('tip');
const $canvas     = document.getElementById('canvas-container');
const $svg        = document.getElementById('canvas-svg');
const $overlay    = document.getElementById('inputs-overlay');
const $infoBar    = document.getElementById('info-bar');
const $solveBtn   = document.getElementById('solve-btn');
const $status     = document.getElementById('status');

// SVG 元素
const SVG_NS = 'http://www.w3.org/2000/svg';
const svgEdges = [];          // 4 条实线
const svgDashes = [];         // 2 条虚线
const svgVertexLabel = {};    // '1'..'4', 'C'
const svgVertexHL    = {};    // 选中高亮圈
let   svgCDot;                 // C 点小红圆点
let   svgSelLine;              // 选中两点之间的虚线

// 输入框元素
const inputEls = {};          // field -> <input>
const wrapEls  = {};          // field -> wrapper div

// ============================================================
// 初始化
// ============================================================
function init() {
  buildSceneItems();
  buildInputs();
  attachEvents();
  updateTip();
  fitToView();
  layout();
}

function buildSceneItems() {
  // 4 条实线 (边41, 边23, 边43, 边12)
  for (let i = 0; i < 4; i++) {
    const el = document.createElementNS(SVG_NS, 'line');
    el.setAttribute('stroke', '#285ac8');
    el.setAttribute('stroke-width', '2');
    el.setAttribute('stroke-linecap', 'round');
    $svg.appendChild(el);
    svgEdges.push(el);
  }
  // 2 条虚线 (顶宽 4-2, 底宽 1-3)
  for (let i = 0; i < 2; i++) {
    const el = document.createElementNS(SVG_NS, 'line');
    el.setAttribute('stroke', '#a0a0a0');
    el.setAttribute('stroke-width', '1.2');
    el.setAttribute('stroke-dasharray', '5,4');
    $svg.appendChild(el);
    svgDashes.push(el);
  }
  // 选中两点之间的虚线
  svgSelLine = document.createElementNS(SVG_NS, 'line');
  svgSelLine.setAttribute('stroke', '#f58220');
  svgSelLine.setAttribute('stroke-width', '1.5');
  svgSelLine.setAttribute('stroke-dasharray', '5,3');
  svgSelLine.style.display = 'none';
  $svg.appendChild(svgSelLine);
  // C 点
  svgCDot = document.createElementNS(SVG_NS, 'circle');
  svgCDot.setAttribute('r', '2.5');
  svgCDot.setAttribute('fill', '#dc4646');
  $svg.appendChild(svgCDot);
  // 顶点标号 + 选中圈
  for (const v of VERTEX_NAMES) {
    const t = document.createElementNS(SVG_NS, 'text');
    t.textContent = v;
    t.setAttribute('font-family', 'Arial, sans-serif');
    t.setAttribute('font-size', v === 'C' ? '10' : '12');
    t.setAttribute('font-weight', 'bold');
    t.setAttribute('fill', '#1e1e1e');
    t.setAttribute('text-anchor', 'middle');
    t.setAttribute('dominant-baseline', 'middle');
    $svg.appendChild(t);
    svgVertexLabel[v] = t;

    const hl = document.createElementNS(SVG_NS, 'circle');
    hl.setAttribute('r', '10');
    hl.setAttribute('fill', 'none');
    hl.setAttribute('stroke', '#f58220');
    hl.setAttribute('stroke-width', '2.2');
    hl.style.display = 'none';
    $svg.appendChild(hl);
    svgVertexHL[v] = hl;
  }
}

function buildInputs() {
  for (const f of FIELD_NAMES) {
    const wrap = document.createElement('div');
    wrap.className = 'input-wrap';
    const inp = document.createElement('input');
    inp.type = 'text';
    inp.placeholder = FIELD_LABELS[f];
    inp.dataset.field = f;
    // 锁定模式下,mousedown 阻止默认 -> 阻止 focus
    inp.addEventListener('mousedown', onInputMouseDown);
    inp.addEventListener('dblclick',  onInputDblClick);
    inp.addEventListener('focus',     onInputFocus);
    inp.addEventListener('blur',      onInputBlur);
    inp.addEventListener('input',     onInputChange);
    wrap.appendChild(inp);
    $overlay.appendChild(wrap);
    inputEls[f] = inp;
    wrapEls[f]  = wrap;
  }
}

function attachEvents() {
  $clearBtn.addEventListener('click', clearAll);
  $axisCheck.addEventListener('change', () => {
    state.axisAligned = $axisCheck.checked;
    updateTip();
  });
  $solveBtn.addEventListener('click', solve);
  $canvas.addEventListener('wheel',     onWheel, { passive: false });
  $canvas.addEventListener('mousedown', onCanvasMouseDown);
  document.addEventListener('mousemove', onMouseMove);
  document.addEventListener('mouseup',   onMouseUp);
  $canvas.addEventListener('contextmenu', e => e.preventDefault());

  window.addEventListener('resize', () => {
    fitToView();
    layout();
  });
}

// ============================================================
// 几何坐标 / 视图变换
// ============================================================
function vertexScene(name) {
  const g = state.geometry;
  if (g) {
    if (name === '1') return { x: 0, y: 0 };
    if (name === '2') return { x: g.x2, y: g.y2 };
    if (name === '3') return { x: g.w, y: 0 };
    if (name === '4') return { x: g.x4, y: g.y4 };
    if (name === 'C') {
      // 1-2 与 4-3 的交点
      const denom = g.x2 + g.y2 * (g.w - g.x4) / g.y4;
      const t = g.w / denom;
      return { x: t * g.x2, y: t * g.y2 };
    }
  }
  // 占位形状
  const ph = {
    '1': { x: 0,   y: 0   },
    '2': { x: 100, y: 100 },
    '3': { x: 100, y: 0   },
    '4': { x: 0,   y: 100 },
    'C': { x: 50,  y: 50  },
  };
  return ph[name];
}

function sceneToScreen(p) {
  const w = $canvas.clientWidth;
  const h = $canvas.clientHeight;
  return {
    x: w / 2 + (p.x - state.view.cx) * state.view.scale,
    y: h / 2 - (p.y - state.view.cy) * state.view.scale,    // y 翻转(场景 y 朝上)
  };
}

function screenToScene(p) {
  const w = $canvas.clientWidth;
  const h = $canvas.clientHeight;
  return {
    x: state.view.cx + (p.x - w / 2) / state.view.scale,
    y: state.view.cy - (p.y - h / 2) / state.view.scale,
  };
}

function fitToView() {
  if (!$canvas.clientWidth) return;
  const verts = ['1', '2', '3', '4'].map(vertexScene);
  const xs = verts.map(p => p.x);
  const ys = verts.map(p => p.y);
  const minX = Math.min(...xs),  maxX = Math.max(...xs);
  const minY = Math.min(...ys),  maxY = Math.max(...ys);
  const bbW  = Math.max(maxX - minX, 1);
  const bbH  = Math.max(maxY - minY, 1);
  const w    = $canvas.clientWidth;
  const h    = $canvas.clientHeight;
  const margin = 0.18;
  state.view.scale = Math.min((1 - 2*margin) * w / bbW, (1 - 2*margin) * h / bbH);
  state.view.cx    = (minX + maxX) / 2;
  state.view.cy    = (minY + maxY) / 2;
}

// ============================================================
// 排版 (每次几何/视图变化都调一次)
// ============================================================
function layout() {
  if (!$canvas.clientWidth) return;
  const v = {};
  for (const n of VERTEX_NAMES) v[n] = sceneToScreen(vertexScene(n));

  setLine(svgEdges[0],  v['1'], v['4']);   // 边41
  setLine(svgEdges[1],  v['2'], v['3']);   // 边23
  setLine(svgEdges[2],  v['4'], v['3']);   // 边43
  setLine(svgEdges[3],  v['1'], v['2']);   // 边12
  setLine(svgDashes[0], v['4'], v['2']);   // 顶宽
  setLine(svgDashes[1], v['1'], v['3']);   // 底宽

  // 顶点标号
  positionVertexLabel('1', v['1'], -10, +12);
  positionVertexLabel('2', v['2'], +10, -10);
  positionVertexLabel('3', v['3'], +10, +12);
  positionVertexLabel('4', v['4'], -10, -10);
  positionVertexLabel('C', v['C'], -12, -2);

  // 选中圈
  for (const n of VERTEX_NAMES) {
    const hl = svgVertexHL[n];
    hl.setAttribute('cx', v[n].x);
    hl.setAttribute('cy', v[n].y);
    const on = (n === state.selectedStart || n === state.selectedEnd);
    hl.style.display = on ? 'block' : 'none';
  }

  // C 红点
  svgCDot.setAttribute('cx', v['C'].x);
  svgCDot.setAttribute('cy', v['C'].y);

  // 选中两点的连线
  if (state.selectedStart && state.selectedEnd) {
    setLine(svgSelLine, v[state.selectedStart], v[state.selectedEnd]);
    svgSelLine.style.display = 'block';
  } else {
    svgSelLine.style.display = 'none';
  }

  // 14 个输入框
  positionInputAlong('edge41',      v['1'], v['4']);
  positionInputAlong('edge23',      v['3'], v['2']);
  positionInputAlong('edge43',      v['4'], v['3'], 14);
  positionInputAlong('edge12',      v['1'], v['2'], -14);
  positionInputAlong('edge13_full', v['1'], v['3'], 14);
  positionInputAlong('seg4C',       v['4'], v['C']);
  positionInputAlong('seg2C',       v['C'], v['2']);
  positionInputAlong('seg1C',       v['1'], v['C']);
  positionInputAlong('seg3C',       v['C'], v['3']);
  positionInputAtCorner('angle1', v['1'], -1, +1);
  positionInputAtCorner('angle2', v['2'], +1, -1);
  positionInputAtCorner('angle3', v['3'], +1, +1);
  positionInputAtCorner('angle4', v['4'], -1, -1);
  positionInputAtCorner('angleC', v['C'], +1, +1, 24);
}

function setLine(el, a, b) {
  el.setAttribute('x1', a.x);
  el.setAttribute('y1', a.y);
  el.setAttribute('x2', b.x);
  el.setAttribute('y2', b.y);
}

function positionVertexLabel(name, p, dx, dy) {
  const el = svgVertexLabel[name];
  el.setAttribute('x', p.x + dx);
  el.setAttribute('y', p.y + dy);
}

function positionInputAlong(field, pa, pb, perpOffset = 0) {
  const wrap = wrapEls[field];
  const dx = pb.x - pa.x;
  const dy = pb.y - pa.y;
  const L = Math.hypot(dx, dy);
  if (L < 1e-6) return;
  let angle = Math.atan2(dy, dx) * 180 / Math.PI;
  if (angle > 90) angle -= 180;
  else if (angle <= -90) angle += 180;

  let mx = (pa.x + pb.x) / 2;
  let my = (pa.y + pb.y) / 2;
  if (perpOffset) {
    mx += -dy / L * perpOffset;
    my +=  dx / L * perpOffset;
  }
  wrap.style.left = `${mx}px`;
  wrap.style.top  = `${my}px`;
  wrap.style.transform = `translate(-50%, -50%) rotate(${angle}deg)`;
}

function positionInputAtCorner(field, pv, dx, dy, dist = 22) {
  const wrap = wrapEls[field];
  const norm = Math.hypot(dx, dy);
  const cx = pv.x + dx / norm * dist;
  const cy = pv.y + dy / norm * dist;
  wrap.style.left = `${cx}px`;
  wrap.style.top  = `${cy}px`;
  wrap.style.transform = `translate(-50%, -50%)`;
}

// ============================================================
// 输入框事件
// ============================================================
function onInputMouseDown(e) {
  if (state.locked) e.preventDefault();   // 阻止 focus
}
function onInputDblClick(e) {
  if (state.locked) {
    e.target.focus();
    e.target.select();
  }
}
function onInputFocus(e) {
  const f = e.target.dataset.field;
  if (state.values[f]) {
    e.target.value = state.values[f];
    setTimeout(() => e.target.select(), 0);
  }
}
function onInputBlur(e) {
  const f = e.target.dataset.field;
  const m = (e.target.value || '').match(/[-+]?\d*\.?\d+/);
  if (m) {
    state.values[f] = m[0];
    e.target.value = formatWithUnit(f, parseFloat(m[0]));
  } else {
    state.values[f] = '';
    e.target.value = '';
  }
}
function onInputChange(e) {
  const f = e.target.dataset.field;
  if (state.autoFilled.has(f)) {
    state.autoFilled.delete(f);
    e.target.classList.remove('auto-filled');
  }
}

function formatWithUnit(field, v) {
  const isAngle = ANGLE_FIELDS.has(field);
  return (isAngle ? v.toFixed(2) : v.toFixed(3)) + (isAngle ? '°' : 'm');
}

// ============================================================
// 画布事件 (滚轮缩放, 中键平移, 顶点选中)
// ============================================================
function onWheel(e) {
  e.preventDefault();
  const factor = e.deltaY < 0 ? 1.18 : 1 / 1.18;
  const rect = $canvas.getBoundingClientRect();
  const mx = e.clientX - rect.left;
  const my = e.clientY - rect.top;
  // 鼠标对应的 scene 坐标
  const sceneAtMouse = screenToScene({ x: mx, y: my });
  state.view.scale *= factor;
  // 调整 cx,cy 让 sceneAtMouse 仍然落到 (mx,my)
  const w = $canvas.clientWidth, h = $canvas.clientHeight;
  state.view.cx = sceneAtMouse.x - (mx - w / 2) / state.view.scale;
  state.view.cy = sceneAtMouse.y + (my - h / 2) / state.view.scale;
  layout();
}

function onCanvasMouseDown(e) {
  // 点在输入框上 -> 让输入框自己处理
  if (e.target.tagName === 'INPUT') return;

  if (e.button === 1) {                    // 中键 = 平移
    e.preventDefault();
    state.panLast = { x: e.clientX, y: e.clientY };
    $canvas.classList.add('panning');
    return;
  }
  if (e.button === 2) {                    // 右键 = 清选中
    e.preventDefault();
    clearSelection();
    return;
  }
  if (e.button === 0 && state.geometry) {  // 左键 = 顶点选中
    const rect = $canvas.getBoundingClientRect();
    const v = nearestVertex(e.clientX - rect.left, e.clientY - rect.top);
    if (v) handleVertexSelect(v);
  }
}

function onMouseMove(e) {
  if (!state.panLast) return;
  const dx = e.clientX - state.panLast.x;
  const dy = e.clientY - state.panLast.y;
  state.view.cx -= dx / state.view.scale;
  state.view.cy += dy / state.view.scale;       // 注意 y 翻转
  state.panLast = { x: e.clientX, y: e.clientY };
  layout();
}

function onMouseUp() {
  if (state.panLast) {
    state.panLast = null;
    $canvas.classList.remove('panning');
  }
}

function nearestVertex(px, py) {
  let best = null, bestD = 22;             // 阈值 22px
  for (const v of VERTEX_NAMES) {
    const p = sceneToScreen(vertexScene(v));
    const d = Math.hypot(px - p.x, py - p.y);
    if (d < bestD) { best = v; bestD = d; }
  }
  return best;
}

function handleVertexSelect(v) {
  if (state.selectedStart === null || state.selectedEnd !== null) {
    state.selectedStart = v;
    state.selectedEnd = null;
  } else if (v === state.selectedStart) {
    state.selectedStart = null;
  } else {
    state.selectedEnd = v;
  }
  updateSelectionInfo();
  layout();
}

function clearSelection() {
  state.selectedStart = null;
  state.selectedEnd = null;
  updateSelectionInfo();
  layout();
}

function updateSelectionInfo() {
  if (state.selectedStart === null) {
    $infoBar.textContent = defaultTip();
    return;
  }
  if (state.selectedEnd === null) {
    $infoBar.textContent = `已选 ${state.selectedStart},再点一个顶点`;
    return;
  }
  const a = vertexScene(state.selectedStart);
  const b = vertexScene(state.selectedEnd);
  const dx = b.x - a.x, dy = b.y - a.y;
  const dist    = Math.hypot(dx, dy);
  const bearing = ((Math.atan2(dx, dy) * 180 / Math.PI) + 360) % 360;
  $infoBar.textContent =
    `${state.selectedStart} → ${state.selectedEnd}    距离 ${dist.toFixed(3)} m    航向 ${bearing.toFixed(2)}°`;
}

function defaultTip() {
  return state.geometry
    ? '滚轮缩放 · 中键拖动 · 双击输入框编辑 · 点 2 顶点测距/航向'
    : '滚轮缩放 · 中键拖动 · 单击输入框编辑';
}

function updateTip() {
  $tip.textContent = state.axisAligned
    ? '💡 轴对齐模式: 最少 3 项。注意 角1=角2、角3=角4 自动成立。'
    : '💡 一般四边形: 最少 5 项。注意 角1+角4+中C ≡ 180°。';
}

// ============================================================
// 锁定状态切换 (推算前=单击编辑, 推算后=双击编辑)
// ============================================================
function setLocked(lk) {
  state.locked = lk;
  for (const f of FIELD_NAMES) wrapEls[f].classList.toggle('locked', lk);
}

// ============================================================
// 求解 / 清空
// ============================================================
async function solve() {
  // 收集已知量
  const knowns = {};
  for (const f of FIELD_NAMES) {
    if (state.autoFilled.has(f)) continue;
    const v = parseFloat(state.values[f] || '');
    if (isNaN(v) || v <= 0) continue;
    if (ANGLE_FIELDS.has(f) && v >= 180) {
      setStatus(`❌ ${FIELD_LABELS[f]} 必须 < 180°`, 'err');
      return;
    }
    knowns[f] = v;
  }
  const needed = state.axisAligned ? 3 : 5;
  if (Object.keys(knowns).length < needed) {
    const mode = state.axisAligned ? '轴对齐' : '一般';
    setStatus(`❌ ${mode}模式需要至少 ${needed} 项,当前 ${Object.keys(knowns).length} 项`, 'err');
    return;
  }
  if (!inTauri) {
    setStatus('需要在 Tauri app 内运行才能调用求解器', 'err');
    return;
  }

  try {
    // Tauri 1 用 window.__TAURI__.invoke; Tauri 2 用 window.__TAURI__.core.invoke
    const t = window.__TAURI__;
    const invoke = (t.core && t.core.invoke) ? t.core.invoke : t.invoke;
    const res = await invoke('solve_butterfly', {
      req: { knowns, axis_aligned: state.axisAligned },
    });
    state.geometry = res.geometry;

    // 用派生量自动填空白格子
    state.autoFilled.clear();
    for (const f of FIELD_NAMES) {
      const inp = inputEls[f];
      if (f in knowns) {
        inp.classList.remove('auto-filled');
        continue;
      }
      const v = res.derived[derivedKey(f)];
      if (v == null) continue;
      const isAngle = ANGLE_FIELDS.has(f);
      state.values[f] = isAngle ? v.toFixed(2) : v.toFixed(3);
      inp.value       = formatWithUnit(f, v);
      inp.classList.add('auto-filled');
      state.autoFilled.add(f);
    }
    setLocked(true);
    state.selectedStart = null;
    state.selectedEnd = null;
    fitToView();
    layout();
    updateSelectionInfo();
    const total = FIELD_NAMES.length;
    setStatus(`✓ 推算完成 (用户输入 ${Object.keys(knowns).length} 项,其余 ${total - Object.keys(knowns).length} 项已推算)`, 'ok');
  } catch (e) {
    setStatus(`❌ ${e}`, 'err');
  }
}

function derivedKey(f) {
  // Rust 端 DerivedValues 的字段命名 (snake_case)
  if (f === 'angleC') return 'angle_c';
  if (f === 'seg4C')  return 'seg4_c';
  if (f === 'seg2C')  return 'seg2_c';
  if (f === 'seg1C')  return 'seg1_c';
  if (f === 'seg3C')  return 'seg3_c';
  return f;
}

function clearAll() {
  for (const f of FIELD_NAMES) {
    state.values[f] = '';
    inputEls[f].value = '';
    inputEls[f].classList.remove('auto-filled');
  }
  state.autoFilled.clear();
  state.geometry = null;
  state.selectedStart = null;
  state.selectedEnd   = null;
  setLocked(false);
  fitToView();
  layout();
  updateSelectionInfo();
  setStatus('数据已清空', 'normal');
}

function setStatus(text, kind = 'normal') {
  $status.textContent = text;
  $status.style.color =
    kind === 'ok'  ? '#16a34a' :
    kind === 'err' ? '#dc2626' : '#2563eb';
}

// ============================================================
// 启动
// ============================================================
window.addEventListener('DOMContentLoaded', init);
