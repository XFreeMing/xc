import a from './a.mjs'
import b from './b.mjs'
import cset from './c.mjs'
import d from './d.mjs'
import {chapters} from '../catalog.mjs'
const ink = '#172339'
const paint = (f,t,w) => ' fill="'+f+'" stroke="'+t+'" stroke-width="'+w+'"'
const p = (d,f='none',t=ink,w=2.2)=>'<path d="'+d+'"'+paint(f,t,w)+'/>'
const c = (x,y,r,f,t=ink,w=2.2)=>'<circle cx="'+x+'" cy="'+y+'" r="'+r+'"'+paint(f,t,w)+'/>'
const e = (x,y,rx,ry,f,t=ink,w=2.2)=>'<ellipse cx="'+x+'" cy="'+y+'" rx="'+rx+'" ry="'+ry+'"'+paint(f,t,w)+'/>'
const l = (d,t=ink,w=2)=>p(d,'none',t,w)
const g = (tr,body)=>'<g transform="'+tr+'">'+body+'</g>'
const s = (x,y,r,f='#fff7c4')=>g('translate('+x+' '+y+') scale('+(r/10)+')',p('M0-11Q1-1 8 0Q1 1 0 11Q-1 1-8 0Q-1-1 0-11Z',f,'none'))
const kit = {p,c,e,l,g,s}
export const motifs = {...a(kit), ...b(kit), ...cset(kit), ...d(kit)}
const frame = [
  'M50 0a50 50 0 1 1 0 100a50 50 0 1 1 0-100',
  'M29 1H71L99 29V71L71 99H29L1 71V29Z',
  'M50 -4Q65 7 98 8V47Q98 83 50 105Q2 83 2 47V8Q35 7 50 -4Z',
  'M50 -4Q59 -4 68 4Q95 2 96 31Q113 50 96 69Q95 98 68 96Q50 112 32 96Q5 98 4 69Q-13 50 4 31Q5 2 32 4Q41 -4 50 -4Z',
  'M50 -8L68 4L91 9L96 32L108 50L96 68L91 91L68 96L50 108L32 96L9 91L4 68L-8 50L4 32L9 9L32 4Z'
]
export function emblem({id,name,rarity,section}) {
  const {light,dark} = chapters[section]
  const rim = frame[rarity-1]
  const metal = rarity===1 ? ['#fffee0','#c9e2ef','#8bacc9','#effaff','#7b95aa'] : ['#fffad0','#ffd985','#bd7726','#ffe99d','#ad5b1f']
  const gold = 'url(#gold)'
  const pair = part=>part+g('translate(100 0) scale(-1 1)',part)
  const side = p('M27 75L16 106L31 101L41 112L52 83Z',dark,ink,2.8)+p('M28 82L21 101L32 97L39 105L45 89Z',light,'none') +p('M23 95L31 86L41 96L32 93Z',dark,'none')
  const sparkles = [[20,35],[75,25],[24,69],[79,65],[39,16],[58,83],[15,55]].map(([x,y],i)=>i%3===id%3?s(x,y,3,light):c(x,y,.9,'#fffcdb','none')).join('')
  const jewel = p('M40 96L50 88L60 96L50 105Z',gold,ink,1.6)+p('M44 96L50 91L56 96L50 101Z',dark,ink,1)+p('M44 96L50 91L56 96Z',light,'none')+l('M47 96l3-2','#fff',1.2)
  return '<svg xmlns="http://www.w3.org/2000/svg" width="360" height="378" viewBox="-10 -11 120 126" stroke-linejoin="round" stroke-linecap="round"><title>'+name+'</title>'+
  '<defs><linearGradient id="gold" x2=".34" y2="1">'+metal.map((color,i)=>'<stop offset="'+[0,.29,.49,.7,1][i]+'" stop-color="'+color+'"/>').join('')+'</linearGradient>'+
  '<radialGradient id="lake" cy=".25" r=".8"><stop stop-color="'+dark+'"/><stop offset="1" stop-color="#102239"/></radialGradient></defs>'+
  pair(side)+g('translate(0 2)',p(rim,'#653f2c',ink,3))+p(rim,gold,ink,2.8)+g('translate(2 2) scale(.96)',l(rim,metal[0],1.25))+
  c(50,50,44.4,'url(#lake)',ink,2.4)+c(50,50,41.9,'none',light,1.15)+
  '<g opacity=".28">'+pair(l('M11 52Q15 76 36 86M13 39Q19 20 39 13',light,1.1))+'</g>'+sparkles+
  (rarity>=3?pair(p('M6 43L11 50L6 57L1 50Z',gold,ink,1.4)+c(6,50,1.8,light,'none')):'')+
  (rarity===5?g('translate(0 -1)',p('M36 4L39 -4L46 0L50 -8L54 0L61 -4L64 4L50 9Z',gold,ink,1.8)+p('M46 3L50 -3L54 3L50 6Z',light,ink,1.3)):'')+
  motifs[id]+jewel+s(17,17,5,'#fffde1')+'</svg>'
}
