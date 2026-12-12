import {$,el} from './elements.js'

const reduced = matchMedia('(prefers-reduced-motion: reduce)')
const cursor = el('div', 'cursor')
const panel = document.querySelector('main')
export function reveal(node = panel, origin = 'none') {
  if (reduced.matches) return
  node.animate([{opacity: .3, transform: origin}, {opacity:1, transform:'none'}],
    {duration:85, easing:'cubic-bezier(.15,.7,.25,1)'})
}

export function selection(node) {
  if (!node || $('workspace').hidden || node.classList.contains('answer')) {
    cursor.remove()
    return
  }
  const move = cursor.isConnected
  const top = node.offsetTop
  const height = node.offsetHeight
  if (!move) $('results').prepend(cursor)
  cursor.style.height = height + 'px'
  cursor.style.transform = 'translateY(' + top + 'px)'
}
