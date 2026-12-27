// Mise Web interactive editorial behaviors

// ---------- 1. Mobile Navigation Drawer ----------
const menuBtn = document.getElementById('menu-toggle');
const mobileDrawer = document.getElementById('mobile-drawer');

if (menuBtn && mobileDrawer) {
  const closeDrawer = () => {
    mobileDrawer.classList.remove('is-open');
    menuBtn.setAttribute('aria-expanded', 'false');
  };

  menuBtn.addEventListener('click', () => {
    const open = mobileDrawer.classList.toggle('is-open');
    menuBtn.setAttribute('aria-expanded', String(open));
  });

  mobileDrawer.querySelectorAll('a').forEach((link) => {
    link.addEventListener('click', closeDrawer);
  });

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') closeDrawer();
  });
}

// ---------- 3. Live Dual-State Ingredient Scaling Workbench ----------
const RECIPES = {
  lionhead: {
    name: '清炖狮子头',
    baseServings: 2,
    scaled: [
      { name: '三肥七瘦五花肉', amount: 300, unit: 'g' },
      { name: '马蹄（荸荠）', amount: 60, unit: 'g' },
      { name: '高汤或清水', amount: 450, unit: 'ml' },
      { name: '娃娃菜心', amount: 160, unit: 'g' },
      { name: '鸡蛋清', amount: 1, unit: '个' }
    ],
    fixed: [
      { name: '葱姜水', note: '分次打入适量' },
      { name: '海盐', note: '少许（临出锅微调）' },
      { name: '白胡椒粉', note: '一撮' },
      { name: '嫩姜片', note: '2–3 片垫底' }
    ]
  },
  pumpkin: {
    name: '味噌黄油烤南瓜',
    baseServings: 2,
    scaled: [
      { name: '贝贝南瓜（带皮切块）', amount: 420, unit: 'g' },
      { name: '白味噌', amount: 24, unit: 'g' },
      { name: '无盐黄油', amount: 18, unit: 'g' },
      { name: '味淋', amount: 15, unit: 'ml' }
    ],
    fixed: [
      { name: '烘焙白芝麻', note: '出炉撒少许' },
      { name: '现磨黑胡椒', note: '适量' },
      { name: '百里香嫩枝', note: '几枝提香' }
    ]
  },
  vongole: {
    name: '蒜香白酒蛤蜊面',
    baseServings: 2,
    scaled: [
      { name: '新鲜花蛤', amount: 450, unit: 'g' },
      { name: '细扁面（Linguine）', amount: 180, unit: 'g' },
      { name: '干白葡萄酒', amount: 80, unit: 'ml' },
      { name: '特级初榨橄榄油', amount: 30, unit: 'ml' }
    ],
    fixed: [
      { name: '大蒜瓣', note: '拍碎适量' },
      { name: '欧芹碎', note: '一把' },
      { name: '干辣椒碎', note: '按口味少许' },
      { name: '煮面盐水', note: '半勺乳化' }
    ]
  }
};

let activeRecipeKey = 'lionhead';
let currentServings = 2;
const checkedItems = new Set();

const scaledList = document.getElementById('scaled-list');
const fixedList = document.getElementById('fixed-list');
const servingsDisplay = document.getElementById('servings-display');
const recipeActiveName = document.getElementById('recipe-active-name');
const recipeRatioNote = document.getElementById('recipe-ratio-note');

function formatQuantity(val) {
  const rounded = Math.round(val * 10) / 10;
  return Number.isInteger(rounded) ? String(rounded) : rounded.toFixed(1);
}

function renderWorkbench() {
  const recipe = RECIPES[activeRecipeKey];
  const ratio = currentServings / recipe.baseServings;

  if (servingsDisplay) servingsDisplay.textContent = `${currentServings} 人份`;
  if (recipeActiveName) recipeActiveName.textContent = `${recipe.name} · 结构化主料`;
  if (recipeRatioNote) {
    const ratioLabel = Number.isInteger(ratio) ? `${ratio}×` : `${ratio.toFixed(1)}×`;
    recipeRatioNote.textContent = `基准 ${recipe.baseServings} 人份 · 当前 ${ratioLabel}`;
  }

  if (scaledList) {
    scaledList.innerHTML = '';
    recipe.scaled.forEach((item, idx) => {
      const id = `${activeRecipeKey}-s-${idx}`;
      const done = checkedItems.has(id);
      const li = document.createElement('li');
      li.className = `ingredient-row${done ? ' is-done' : ''}`;

      const left = document.createElement('label');
      left.className = 'ingredient-left';
      left.innerHTML = `
        <input type="checkbox" class="sr-only" ${done ? 'checked' : ''} />
        <span class="check-dot" aria-hidden="true">${done ? '✓' : ''}</span>
        <span class="ingredient-name">${item.name}</span>
      `;
      left.querySelector('input').addEventListener('change', () => {
        if (checkedItems.has(id)) checkedItems.delete(id);
        else checkedItems.add(id);
        renderWorkbench();
      });

      const qty = document.createElement('span');
      qty.className = 'ingredient-qty';
      qty.textContent = `${formatQuantity(item.amount * ratio)} ${item.unit}`;

      li.append(left, qty);
      scaledList.appendChild(li);
    });
  }

  if (fixedList) {
    fixedList.innerHTML = '';
    recipe.fixed.forEach((item) => {
      const li = document.createElement('li');
      li.className = 'ingredient-row';
      li.innerHTML = `
        <span class="ingredient-name">${item.name}</span>
        <span class="ingredient-qty--fixed">${item.note}</span>
      `;
      fixedList.appendChild(li);
    });
  }
}

document.querySelectorAll('.recipe-tab').forEach((btn) => {
  btn.addEventListener('click', () => {
    activeRecipeKey = btn.dataset.recipe;
    currentServings = RECIPES[activeRecipeKey].baseServings;
    document.querySelectorAll('.recipe-tab').forEach((b) => {
      b.setAttribute('aria-pressed', String(b === btn));
    });
    renderWorkbench();
  });
});

document.getElementById('servings-dec')?.addEventListener('click', () => {
  currentServings = Math.max(1, currentServings - 1);
  renderWorkbench();
});

document.getElementById('servings-inc')?.addEventListener('click', () => {
  currentServings = Math.min(12, currentServings + 1);
  renderWorkbench();
});

renderWorkbench();

// ---------- 4. Curated Shelf CookLog Toggles ----------
document.querySelectorAll('[data-log-toggle]').forEach((btn) => {
  btn.addEventListener('click', () => {
    const target = document.getElementById(btn.dataset.logToggle);
    if (!target) return;
    const isOpen = target.classList.toggle('is-open');
    btn.setAttribute('aria-expanded', String(isOpen));
    btn.textContent = isOpen ? '收起 CookLog' : '查看最近 CookLog';
  });
});

// ---------- 5. Warm Charcoal Multi-Dish Concentric Timers & Stepper ----------
const TIMERS = {
  pot:  { label: '陶锅慢炖', total: 15 * 60, remaining: 15 * 60, running: false },
  oven: { label: '烤箱刷酱', total: 8 * 60,  remaining: 8 * 60,  running: false }
};

let activeTimerKey = 'pot';
const ringOuter = document.getElementById('ring-outer');
const ringInner = document.getElementById('ring-inner');
const hudTime = document.getElementById('hud-time');
const hudLabel = document.getElementById('hud-label');
const traySummary = document.getElementById('tray-summary');
const timerToggleBtn = document.getElementById('timer-toggle');

const OUTER_CIRC = 2 * Math.PI * 108;
const INNER_CIRC = 2 * Math.PI * 84;
if (ringOuter) ringOuter.style.strokeDasharray = `${OUTER_CIRC}`;
if (ringInner) ringInner.style.strokeDasharray = `${INNER_CIRC}`;

function fmtMMSS(sec) {
  const m = Math.floor(sec / 60);
  const s = sec % 60;
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

function renderTimers() {
  const active = TIMERS[activeTimerKey];
  if (hudTime) hudTime.textContent = fmtMMSS(active.remaining);
  if (hudLabel) {
    hudLabel.textContent = `${active.label} · ${active.running ? '倒计时中' : '已就绪'}`;
  }
  if (timerToggleBtn) {
    timerToggleBtn.textContent = active.running ? '暂停计时' : '启动计时';
  }
  if (ringOuter) {
    const p = TIMERS.pot.remaining / TIMERS.pot.total;
    ringOuter.style.strokeDashoffset = `${OUTER_CIRC * (1 - p)}`;
  }
  if (ringInner) {
    const p = TIMERS.oven.remaining / TIMERS.oven.total;
    ringInner.style.strokeDashoffset = `${INNER_CIRC * (1 - p)}`;
  }
  if (traySummary) {
    traySummary.innerHTML = `陶锅 <strong>${fmtMMSS(TIMERS.pot.remaining)}</strong> · 烤箱 <strong>${fmtMMSS(TIMERS.oven.remaining)}</strong>`;
  }
}

document.querySelectorAll('.timer-chip').forEach((btn) => {
  btn.addEventListener('click', () => {
    activeTimerKey = btn.dataset.timer;
    document.querySelectorAll('.timer-chip').forEach((b) => {
      b.setAttribute('aria-pressed', String(b === btn));
    });
    renderTimers();
  });
});

timerToggleBtn?.addEventListener('click', () => {
  const t = TIMERS[activeTimerKey];
  if (t.remaining === 0) t.remaining = t.total;
  t.running = !t.running;
  renderTimers();
});

document.getElementById('timer-reset')?.addEventListener('click', () => {
  const t = TIMERS[activeTimerKey];
  t.running = false;
  t.remaining = t.total;
  renderTimers();
});

window.setInterval(() => {
  let changed = false;
  Object.values(TIMERS).forEach((t) => {
    if (t.running && t.remaining > 0) {
      t.remaining -= 1;
      if (t.remaining === 0) t.running = false;
      changed = true;
    }
  });
  if (changed) renderTimers();
}, 1000);

renderTimers();

// Step-by-step Cooking Reader
const STEPS = [
  {
    title: '细切粗斩，保留肥瘦颗粒感',
    text: '五花肉去皮切石榴粒大小，再用刀背轻剁十余下。不要用绞肉机打成泥，颗粒之间的空隙才是清炖松软的关键。'
  },
  {
    title: '分次打入葱姜水与蛋清',
    text: '顺同一方向轻拌上劲，加入切好的马蹄碎与一撮白胡椒粉，让肉馅微微黏手即可，切忌过度摔打变紧实。'
  },
  {
    title: '菜叶垫底，微沸入锅不散形',
    text: '陶锅铺两片娃娃菜叶与嫩姜片，高汤保持 85°C 微沸状态。手掌沾冷水团成肉丸，轻滑入锅定型。'
  },
  {
    title: '加盖小火慢炖，临出锅再调盐',
    text: '盖上陶锅盖小火焖炖，顶部可并行开启副灶烤箱计时。出锅前尝一口清汤再补少许海盐，撇去浮油即成。'
  }
];

let stepIdx = 0;
const stepCounter = document.getElementById('step-counter');
const stepTitle = document.getElementById('step-title');
const stepText = document.getElementById('step-text');
const stepPrevBtn = document.getElementById('step-prev');
const stepNextBtn = document.getElementById('step-next');

function renderStep() {
  const s = STEPS[stepIdx];
  if (stepCounter) stepCounter.textContent = `第 ${stepIdx + 1} 步 / 共 ${STEPS.length} 步`;
  if (stepTitle) stepTitle.textContent = s.title;
  if (stepText) stepText.textContent = s.text;
  if (stepPrevBtn) stepPrevBtn.disabled = stepIdx === 0;
  if (stepNextBtn) stepNextBtn.disabled = stepIdx === STEPS.length - 1;
}

stepPrevBtn?.addEventListener('click', () => {
  if (stepIdx > 0) { stepIdx -= 1; renderStep(); }
});
stepNextBtn?.addEventListener('click', () => {
  if (stepIdx < STEPS.length - 1) { stepIdx += 1; renderStep(); }
});

renderStep();

// ---------- 6. AI RecipeDraft Approval Guard ----------
const approvalStatus = document.getElementById('approval-status');
const btnApprove = document.getElementById('btn-approve');
const btnReject = document.getElementById('btn-reject');
const btnResetDraft = document.getElementById('btn-reset-draft');

function setApprovalState(state) {
  if (!approvalStatus || !btnApprove || !btnReject || !btnResetDraft) return;
  approvalStatus.classList.remove('is-approved', 'is-rejected');
  if (state === 'approved') {
    approvalStatus.textContent = '已批准 · 写入私房库';
    approvalStatus.classList.add('is-approved');
    btnApprove.style.display = 'none';
    btnReject.style.display = 'none';
    btnResetDraft.style.display = 'inline-flex';
  } else if (state === 'rejected') {
    approvalStatus.textContent = '已退回 · 原库零变动';
    approvalStatus.classList.add('is-rejected');
    btnApprove.style.display = 'none';
    btnReject.style.display = 'none';
    btnResetDraft.style.display = 'inline-flex';
  } else {
    approvalStatus.textContent = '待人工确认';
    btnApprove.style.display = 'inline-flex';
    btnReject.style.display = 'inline-flex';
    btnResetDraft.style.display = 'none';
  }
}

btnApprove?.addEventListener('click', () => setApprovalState('approved'));
btnReject?.addEventListener('click', () => setApprovalState('rejected'));
btnResetDraft?.addEventListener('click', () => setApprovalState('pending'));

// ---------- 7. Copy Run Command ----------
const copyBtn = document.getElementById('copy-cmd-btn');
const runCmd = document.getElementById('run-cmd');

copyBtn?.addEventListener('click', async () => {
  const text = runCmd?.textContent?.trim() || '';
  if (!text) return;
  try {
    await navigator.clipboard.writeText(text);
    copyBtn.textContent = '已复制';
    window.setTimeout(() => { copyBtn.textContent = '复制命令'; }, 1800);
  } catch {
    copyBtn.textContent = '请手动复制';
  }
});
