// Runs inside the compiled debug app after the first search and font load.
(async () => {
  const frame = () => new Promise(resolve => requestAnimationFrame(resolve))
  // WebKit can acknowledge show before the compositor allocates the window.
  while (innerWidth < 100) await frame()
  await frame()
  const finish = result => window.__TAURI__.core.invoke('window_action', {action: 'check:' + result})
  const panel = document.querySelector('main').getBoundingClientRect()
  const header = document.querySelector('#bar').getBoundingClientRect()
  const footer = document.querySelector('footer').getBoundingClientRect()
  const input = document.getElementById('query')
  const menu = document.getElementById('menu')
  const assert = (ok, reason) => { if (!ok) throw new Error(reason) }
  try {
    assert(document.fonts.check('500 14px Inter'), 'bundled font unavailable')
    assert(Math.abs(panel.width - 706) < 2 && Math.abs(panel.height - 466) < 2, 'palette dimensions')
    assert(header.height === 65 && footer.height === 46, 'header or footer dimensions')
    assert(document.querySelector('[aria-selected=true]'), 'missing selection')
    const key = (key, ctrlKey = false) => input.dispatchEvent(new KeyboardEvent('keydown', {key, ctrlKey, bubbles: true}))
    key('k', true)
    const bounds = menu.getBoundingClientRect()
    assert(!menu.hidden && bounds.width && bounds.left >= panel.left && bounds.bottom <= footer.top, 'actions menu layout')
    key('Escape')
    assert(menu.hidden, 'Escape did not close actions')
    input.value = '2+3*4'
    input.dispatchEvent(new Event('input'))
    for (let i = 0; i < 180 && !document.querySelector('.answer'); i++) await frame()
    assert(document.querySelector('.answer .info div')?.textContent === '14', 'calculator response')
    await finish('ok')
  } catch (error) {
    await finish(String(error) + ' (' + panel.width + ' × ' + panel.height + ')')
  }
})()
