export default function motifs({p,c,e,l,g,s}){
  const ink='#172339', white='#fffde7', cream='#ffe8af', gold='#ffca58', orange='#e88937', mint='#74eac9', teal='#22a28e', red='#e7424d', pink='#ff96af', blue='#5598ed', ice='#a1f4ff'
  const f=(d,fill)=>p(d,fill,'none')
  const dot=(x,y,r,color)=>c(x,y,r,color,'none')
  const petal=g('translate(0 -5)',e(0,-2.5,3.9,5.6,pink,ink,1.1)+l('M-1 -5L0 -2',white,1))
  const flower=(x,y,size)=>g('translate('+x+' '+y+') scale('+size+')',Array.from({length:5},(_,i)=>g('rotate('+(i*72)+')',petal)).join('')+c(0,0,3,gold,ink,1.3))
  const track=(x,y,a,size)=>g('translate('+x+' '+y+') rotate('+a+') scale('+size+')', p('M-5 0Q-10 -16 -2 -18Q8 -20 7 -8L5 0ZM-5 3H5Q6 11 0 11T-5 3Z',cream,ink,1.7)+l('M-4 -7H4M-4 -12H4',orange,1.8))
  const spikes=Array.from({length:5},(_,i)=>g('translate('+(34-i*2.5)+' '+(67-8*i)+') rotate('+(-24+8*i)+')',p('M0 4Q-12 1 -10 -9Q0 -8 0 4Z',gold,ink,1.6)+p('M0 4Q0 -8 8 -9Q12 1 0 4Z',orange,ink,1.6)+l('M3 0l3-5m-9 5l-4-5',cream,1.6))).join('')
  const ear=l('M53 83Q32 70 23 32',ink,5)+l('M53 83Q32 70 23 32',gold,2.5)+spikes+p('M23 32Q13 25 21 16Q29 21 23 32Z',gold)+l('M22 28l-1-7',white,1.4)
  const pair=body=>body+g('translate(100 0) scale(-1 1)',body)
  return {
    91:p('M22 40V32H36V40M60 40L64 29H74L76 40',gold)+p('M17 39Q17 35 21 35H79Q83 35 83 40V68Q83 74 77 74H23Q17 74 17 68Z',cream)+p('M17 46H83V67H17Z',teal)+f('M19 49H81V55H19Z',mint)+p('M24 39H32V43H24Z',red,ink,1.2)+
       c(51,55,21,gold)+c(51,55,16,'#344476')+c(51,55,10,blue)+dot(46,49,4,white)+dot(54,58,3,ice)+l('M66 50Q70 62 57 69',cream)+s(69,26,13)+s(80,32,5),
    92:g('rotate(26 50 50)',p('M42 31L41 16H59L58 31',orange)+l('M45 19H54M47 24h3',cream)+p('M41 26H59V41Q74 42 74 55V72Q74 81 64 81H36Q26 81 26 72V55Q26 42 41 41Z',ice)+
       p('M28 61Q40 54 52 62T72 61V73Q72 79 64 79H35Q28 79 28 73Z',blue,'none')+g('rotate(-44 50 59)',p('M43 40H57V76Q50 80 43 76Z',cream)+e(50,40,7,3,white)+p('M42 54H58V60H42Z',red,ink,1.4)+l('M47 45v6m1 12v9',orange,1.6))+
       p('M39 26H61V32H39Z',mint)+l('M31 62V54Q31 48 38 47M65 76q4-1 4-6M45 36v4',white,3))+s(22,43,6)+s(73,58,5),
    93:l('M24 75Q32 54 49 47L68 44L78 30M39 53L41 27M55 45L71 61',ink,8)+l('M24 75Q32 54 49 47L68 44L78 30M39 53L41 27M55 45L71 61','#ac523e',4)+
       l('M26 64Q28 56 34 54M55 42l10-2',white,4)+flower(41,28,.78)+flower(34,53,1.17)+flower(65,39,1.38)+flower(69,63,.9)+dot(51,72,2.6,ice)+dot(26,39,2,ice)+s(55,21,5)+s(46,65,6),
    94:p('M35 84Q7 65 46 48Q67 39 50 17C88 38 63 48 56 55Q38 69 71 80Q54 90 35 84Z',mint)+f('M36 82Q15 66 49 49Q23 65 55 84Z',teal)+track(44,67,29,.96)+track(58,48,45,.72)+track(59,29,-21,.5)+s(47,18,7)+l('M22 53l-3-8m5 4l1-8M72 63l6-6m-50-5l4-3',gold,2.5),
    95:g('rotate(-26 50 50)',p('M21 66L27 51L24 39Q28 26 43 26Q48 11 57 14L62 21Q73 20 76 34L70 39Q86 59 61 71Q42 82 29 77Z',cream)+
       p('M27 51Q60 57 70 39Q87 60 59 69Q42 76 27 68Z',pink)+p('M29 65Q48 68 63 56Q56 75 33 71Z',red)+p('M43 26Q49 37 69 36Q58 49 44 42Q34 36 43 26Z',gold)+
       l('M56 20l-3 6l9 1m-32 15q4-11 6-10M32 48q16 5 28-2',orange,3)+l('M38 29L32 36M63 24l5 3M38 57q13 1 20-3',white,3))+s(23,25,6)+s(78,53,5),
    96:p('M21 65L34 51H70L78 62L65 82H28Z',cream)+p('M28 66L44 61H67L60 77H33Z',red,ink,1.4)+l('M36 69L55 67M43 72L58 71M47 66v9',cream)+
       g('rotate(18 50 45)',p('M34 51V27H66V51Z',mint)+p('M34 32L55 37V54L34 48Z',teal)+p('M55 37L66 32V49L55 54Z','#15627c')+p('M34 28L45 21L66 27L55 36Z',mint)+
       c(50,23,9,gold)+c(50,23,4,ink)+p('M30 44L55 50L70 43V52L55 60L30 53Z',red)+l('M39 34V42M35 49l17 5',cream,2.5))+
       l('M54 22Q76 14 74 35L80 50',ink,6)+l('M54 22Q76 14 74 35L80 50',red,3)+p('M75 36L72 51L82 47Z',gold)+s(24,36,6),
    97:l('M20 56Q7 78 44 76Q64 72 58 62Q52 55 46 66Q40 78 62 83',cream,2.1)+
       p('M16 43L79 21L62 72L48 60L36 69L35 51Z',white)+p('M35 51L79 21L44 54L36 69Z',blue)+p('M44 54L79 21L62 72Z',ice)+p('M44 54L50 60L36 69Z',teal)+l('M49 54L65 39',white)+s(31,31,7)+s(73,56,5)+l('M22 52l6 2m-6 8l8-4',gold),
    98:l('M32 53L43 70H57L68 53M50 62V46',cream,2.8)+p('M38 63L45 76H55L62 63Z',orange)+
       p('M39 66Q35 52 50 46Q53 53 57 53L59 66Z',gold)+p('M34 60Q17 31 33 21Q51 9 68 22Q81 32 66 60L56 67H44Z',red)+
       f('M45 65Q31 30 44 19Q55 15 61 25Q66 34 55 65Z',orange)+f('M42 64Q34 53 31 42Q52 58 69 40L65 59L55 66Z',gold)+
       l('M34 28L33 38M32 49Q50 60 68 49',cream,2.5)+e(50,65,12,4,red)+e(50,66,7,2.8,white,'none')+s(50,40,8)+s(23,54,6)+s(71,66,5)+s(77,35,3),
    99:pair(ear)+p('M47 77L35 71L35 82L48 79L65 82L64 70Z',red)+c(50,77,4.2,gold)+s(50,43,15)+s(42,23,5)+s(61,31,4),
    100:pair(p('M50 78L42 76L15 72V45L45 49L50 55Z',red)+p('M50 75Q42 66 19 66V38Q39 36 50 50Z',cream)+
       f('M22 40Q40 41 48 52V65Q39 58 22 59Z',white)+l('M26 51Q36 51 44 57M26 57Q36 57 44 63',orange,1.6)+
       l('M42 46Q26 31 36 21',ice,2)+s(28,30,4)+s(41,36,4,ice))+
       p('M50 11L54 22L66 26L54 30L50 42L46 30L34 26L46 22Z',gold)+s(50,26,8,white)+p('M57 69L57 84L63 78L69 80L67 65Z',teal)+s(72,20,5)+s(49,54,4,gold)
  }
}
