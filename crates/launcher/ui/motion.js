import {$,el} from './elements.js'

const reduced = matchMedia('(prefers-reduced-motion: reduce)')
const cursor = el('div', 'cursor')
const panel = document.querySelector('main')
export function reveal(node = panel, origin = 'scale(.984) translateY(3px)') {
  if (reduced.matches) return
  node.animate([{opacity: .3, transform: origin}, {opacity:1, transform:'none'}],
    {duration:120, easing:'cubic-bezier(.15,.7,.25,1)'})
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

// Animate the content of a single native resize instead of forcing a resize on every frame.
let last = {width: innerWidth, height: innerHeight}
window.addEventListener('resize', () => {
  const {width, height} = last
  last = {width: innerWidth, height: innerHeight}
  if (width < 100 || height < 100 || reduced.matches) return
  const dx = Math.max(0, (width - innerWidth) / 2)
  const dy = Math.max(0, (height - innerHeight) / 2)
  const x = Math.max(0, (innerWidth - width) / 2)
  const y = Math.max(0, (innerHeight - height) / 2)
  panel.animate([{clipPath:'inset(' + y + 'px ' + x + 'px round 17px)', transform:'translateY(' + Math.min(dy,6) + 'px) scaleX(' + (dx ? 1.015 : 1) + ')'},
    {clipPath:'inset(0 round 17px)', transform:'none'}], {duration:125, easing:'ease-out'})
})
