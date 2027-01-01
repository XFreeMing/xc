// Enamel cutouts. Repeated petals, rays, scales and facets share the same axis.
export default function motifs({ p, c, e, l, g, s }) {
  const ink = '#172339', cream = '#fff9dc', light = '#fff1a6', sun = '#ffc953', ochre = '#df7827'
  const pink = '#ffa0ab', red = '#fc5653', garnet = '#c32f51', blush = '#ffe0c5'
  const jade = '#50dfad', mint = '#b6ffce', pine = '#1c9381', teal = '#15617a'
  const ice = '#bdffff', aqua = '#5adcff', sea = '#2979c8', indigo = '#414792'
  const lilac = '#c596ff', violet = '#7952c7', silk = '#e8e8ff'
  const cut = (d, fill) => p(d, fill, 'none')
  const dot = (x, y, r, fill = cream) => c(x, y, r, fill, 'none')
  const turn = (a, x, y, shape) => g(`rotate(${a} ${x} ${y})`, shape)
  const fit = (k, shape) => g(`translate(50 50) scale(${k}) translate(-50 -50)`, shape)
  const mirror = shape => shape + g('translate(100 0) scale(-1 1)', shape)
  const series = (list, paint) => list.map(paint).join('')
  const sprig = (x, y, a, k = 1) => g(`translate(${x} ${y}) rotate(${a}) scale(${k})`,
    p('M0 0Q-14-12 2-26Q14-7 0 0Z', jade) + cut('M1-2L2-23Q10-8 1-2Z', pine) +
    l('M0 0L1-17', mint, 1.6))
  const bloom = (x, y, scale, petal, shadow) => g(`translate(${x} ${y}) scale(${scale})`,
    series([0,72,144,216,288], a => turn(a, 0, 0,
      p('M-3 1C-17-14-7-22 0-18C9-23 13-10 3 1Z', petal, ink, 1.9) +
      cut('M0 0Q-8-6-5-13L0-10L5-14Q6-8 0 0Z', shadow) + l('M-6-14L-4-16', cream, 2.5))) +
    c(0, 0, 5, sun) + dot(-1,-1,2,light))
  const cloud = (x, y, k) => g(`translate(${x} ${y}) scale(${k})`,
    p('M-12 7C-26 5-19-10-11-6C-9-19 9-17 10-5C23-10 23 7 12 7Z', cream) +
    cut('M-17 1Q-11 6-6 0Q0 6 7 0Q14 4 18 0Q17 6 12 6H-12Q-15 6-17 1Z', aqua))
  const seed = (x, y, a, k) => g(`translate(${x} ${y}) rotate(${a}) scale(${k})`,
    l('M0 15V0L-6-3M0 0L-3-6M0 0V-7M0 0L4-6M0 0L6-3', cream, 1.6) +
    e(0, 14, 1.8, 4, sun, ink, .9))
  const wing = p('M49 53C33 53 19 33 18 22C30 20 43 30 49 48Z', aqua) +
    cut('M46 48L23 25Q37 25 46 48Z', ice) +
    p('M48 53Q14 46 14 34Q19 29 25 32Z', sea) +
    cut('M18 34L35 46Q19 40 18 34Z', aqua) +
    p('M49 53Q24 43 21 62Q21 75 33 77Q43 78 49 55Z', lilac) +
    cut('M47 55Q28 55 25 69Q23 51 47 55Z', violet) +
    c(33,63,6,sun) + c(34,62,3,ink) + dot(33,61,1.5) +
    dot(24,38,2) + dot(31,43,1.6) + l('M47 45Q45 31 38 26', sun, 2.4) + dot(38,26,2.2,sun)
  const pan = (x, y) => g(`translate(${x} ${y})`,
    l('M-13 24L0 0L13 24', ink, 5) + l('M-13 24L0 0L13 24', light, 2) +
    p('M-14 23H14Q11 33 0 34Q-11 33-14 23Z', sun) +
    cut('M-10 27H10Q0 37-10 27Z', ochre) + l('M-10 25H10', cream, 1.8) + c(0,0,3,sun))
  const koi = (body, shade, fin) =>
    p('M20 35Q20 18 39 14L36 21L54 13L62 24Z', fin) +
    p('M17 50C17 19 57 3 76 32C61 28 52 34 50 49C48 72 17 73 17 50Z',body) +
    cut('M19 53Q36 71 46 48Q51 24 70 30Q51 30 49 49Q48 60 39 64Q24 69 19 53Z', shade) +
    p('M72 31Q69 25 75 18Q86 28 78 33Q90 32 89 43Q75 43 72 31Z',fin) +
    p('M42 35Q44 20 60 23Q55 33 42 35Z',fin,ink,1.8) +
    l('M22 40Q35 34 46 43', ink, 1.8) + c(32,51,5,ink,cream,1.5) + dot(31,50,1.8) +
    l('M25 34L28 30M32 27L37 24',cream,2.5) + l('M25 57L17 61M29 60L23 68',fin,2)
  const sword = p('M45 60V24L50 12L55 24V60Z', silk) +
    cut('M50 16L54 25V58H50Z', aqua) + l('M50 23V55', sea, 1.6) +
    p('M46 60H54V79L50 84L46 79Z', red) + l('M47 68L53 65M47 74L53 71',sun,2) +
    p('M36 54L45 57H55L64 54L62 62L50 65L38 62Z',sun) +
    p('M45 59L50 54L55 59L50 64Z',jade) + c(50,80,4,sun)
  const plume = (a, k) => g(`rotate(${a} 50 70) translate(50 70) scale(${k})`,
    p('M0 0C-6-12-23-43 0-58C23-43 6-12 0 0Z',jade,ink,2) +
    cut('M0-4V-55Q21-43 0-4Z',pine) + l('M0-1V-24',light,2) +
    e(0,-37,8.5,11.5,sun,ink,1.7) + e(0,-36,5.8,8,teal,ink,1) +
    e(0,-34,3.7,5.1,indigo,'none') + dot(-2,-39,2,ice))
  const peak = (x, y, k, col) => g(`translate(${x} ${y}) scale(${k})`,
    p('M-30 0L0-54L28 0Z',col) + cut('M0-51V-1H26Z',indigo) +
    p('M-15-27L0-54L15-25L5-32L0-26L-6-33Z',cream,ink,1.6) +
    cut('M0-50L12-29L5-34L0-28Z',ice) + l('M-15-15L-10-24',ice,2))
  const mineral = (a, k, main, shadow, glint) =>
    g(`rotate(${a} 50 74) translate(50 74) scale(${k})`,
      p('M0 4L-11-3V-42L0-58L11-42V-3Z',main) +
      cut('M0 2L10-4V-41L0-35Z',shadow) + cut('M-10-42L0-56V-35Z',glint) +
      l('M-10-42L0-35L10-42M0-35V2',ink,1.5) + l('M-7-35V-18',cream,2.6))
  return {
    31: p('M40 82Q47 64 42 48L34 31Q50 44 50 56L70 36Q64 46 54 60L48 83Z',ochre) +
      sprig(44,72,-54,1.1) + sprig(49,73,54,1.1) + sprig(54,43,-22,.9) +
      bloom(33,39,1, pink, red) + bloom(66,47,.91,cream,sun) + s(68,21,6) + s(29,64,3),
    32: g('rotate(27 50 50)',
      p('M46 42H54V80L50 87L46 80Z',teal) + l('M48 54V79',aqua,2) +
      p('M47 55C31 61 40 73 28 77Q27 60 38 53L47 50Z',red) +
      l('M43 54Q34 58 33 68',sun,2) +
      mirror(p('M50 55Q24 49 24 29L20 31L26 18L36 31L31 29Q32 40 50 43Z',sun) +
        cut('M25 28Q29 44 49 46V52Q26 45 25 28Z',ochre) + l('M26 22L29 27',cream,2)) +
      p('M45 47V27L39 30L50 10L61 30L55 27V47Z',ice) +
      cut('M50 14V48H54V25L58 27Z',aqua) +
      p('M40 46L50 37L60 46L50 57Z',sun) + p('M45 46L50 41L55 46L50 52Z',jade,ink,1.6) +
      l('M46 58H54M46 78H54',sun,3)),
    33: p('M27 48Q19 27 28 22Q37 20 45 30Z',sea) +
      p('M22 62Q18 34 45 25Q62 20 72 35L85 41Q81 50 64 46Q39 39 29 65L31 72L21 71Z',aqua) +
      cut('M24 64Q25 37 47 37Q66 37 81 43Q75 47 64 44Q42 37 27 66Z',cream) +
      p('M50 39Q52 55 33 59L41 44',sea) +
      l('M34 36Q49 22 62 30',ice,3) + c(63,36,3,ink) + dot(62,35,1.4) +
      p('M14 58Q25 61 27 69Q30 62 39 62L33 71Q47 67 56 72Q66 77 78 65Q66 84 44 79L25 76Z',aqua) +
      cut('M21 65Q27 72 34 71Q58 74 64 76Q40 73 28 75Z',ice) + s(76,28,6) +
      e(65,58,2.5,4,ice) + e(52,65,3,5,ice),
    34: p('M14 53L43 52L50 55L57 52L86 53L81 75L58 74L50 79L42 74L19 75Z',red) +
      mirror(p('M50 55Q40 46 17 50L20 71Q35 67 50 75Z',cream) +
        cut('M21 66Q38 63 49 70V74Q34 66 21 70Z',sun) +
        l('M25 56Q33 54 40 57M26 61Q34 59 43 63',ochre,1.7)) +
      p('M24 21L48 38L59 16L56 39L70 24L81 32L71 31L60 50L48 55L36 44L22 43L34 38Z',ice) +
      cut('M48 38L57 21L55 41L48 51Z',aqua) + cut('M25 25L48 52L36 43Z',sea) +
      l('M24 21L48 38L56 39L48 54L34 38M56 39L60 50',ink,1.8) +
      cut('M70 25L78 31L70 30Z',red) + s(38,22,4) + s(67,45,4),
    35: l('M18 36L41 48',ink,11) + l('M18 36L41 48',cream,7) +
      series([red,sun,jade,aqua,lilac],(col,i)=>l(`M56 48L${80+i} ${29+9*i}`,col,6)) +
      p('M18 71L46 18L57 22L83 66L73 77Z',sea) +
      p('M46 18L72 76L18 71Z',aqua) +
      cut('M46 22L41 54L21 69Z',ice) + cut('M41 54L70 74L21 70Z',teal) +
      cut('M47 22L56 24L79 63L69 57Z',silk) +
      p('M31 43L46 52L58 43L62 54L46 59L28 50Z',cream,'none') +
      l('M27 64L38 42',cream,2.2) + s(46,54,7) + s(60,18,4) + s(29,27,5),
    36: l('M38 82Q53 64 37 42',ink,7) + l('M38 82Q53 64 37 42',jade,3) +
      sprig(44,73,50,1.15) + sprig(41,77,-56,.92) +
      series([-10,-34,-58,-82,-106,-130,-154,-178,-202,-226,-250],a=>
        turn(a,37,43,seed(37,25,0,.96))) +
      c(37,43,6,sun) + dot(35,41,2.5) + seed(58,23,35,1.07) +
      seed(76,34,57,1.24) + seed(73,54,70,.88) + s(56,44,4) + s(66,17,3),
    37: g('rotate(-32 50 50)',
      p('M15 30H28C21 14 47 14 40 30H51V45C66 36 66 64 51 55V70H15V56C29 65 29 35 15 44Z',sun) +
      cut('M16 69V60Q21 68 31 64L50 58V69Z',ochre) +
      l('M19 38V34H32L30 27',light,3) +
      p('M51 30H85V44C69 35 69 65 85 56V70H73C80 86 53 86 60 70H51V55C66 64 66 36 51 45Z',aqua) +
      cut('M52 68L82 59L84 69H72Q74 79 66 80Q62 79 61 76L67 69Z',sea) +
      l('M55 38V34H81',ice,3) + s(35,48,6) + s(69,49,5)),
    38: p('M36 66Q58 57 37 42L23 35Q40 33 51 43L62 27H67L55 49Q61 59 55 66Z',ochre) +
      l('M48 61Q57 53 43 41',sun,2) +
      p('M20 45Q12 36 24 31Q30 18 44 29Q51 30 47 41Q38 46 20 45Z',jade) +
      cut('M19 40Q34 42 47 34L46 40Q32 45 21 44Z',pine) +
      p('M43 30Q38 22 49 20Q55 10 65 21Q79 20 77 31Q57 36 43 30Z',jade) +
      p('M55 52Q49 43 60 40Q69 31 76 41Q86 42 84 50Q72 56 55 52Z',pine) +
      l('M27 34Q31 28 37 31M50 24Q54 18 60 21M61 44Q66 39 71 41',mint,3) +
      p('M25 64H75L68 80H32Z',red) + cut('M61 66L53 79H67L72 66Z',garnet) +
      p('M24 60H76V67H24Z',sun) + l('M30 63H57',cream,2) + s(49,73,5),
    39: series([ink,red,sun,jade,aqua,violet,ink],(col,i)=>
      l(`M${14+i*4.3} 59A${36-i*4.3} ${36-i*4.3} 0 0 1 ${86-i*4.3} 59`,col,i===0?8:i===6?2:6)) +
      cloud(29,63,.89) + cloud(71,63,.89) + s(50,62,9) + s(39,76,4) + s(60,75,4) +
      s(24,29,6) + s(71,25,5),
    40: fit(.96, mirror(wing) + e(50,55,4,14,sun) + c(50,41,4.3,sun) +
      l('M48 53H52M48 59H52',ochre,1.6) + s(50,23,5) + s(76,50,4) + s(22,50,4)),
    41: p('M20 33L64 21L76 65L32 77Z',cream) +
      l('M28 40L59 31M32 52L63 43M35 64L67 55',ochre,2) +
      g('rotate(-43 43 42)',p('M37 61H49V85Q43 95 37 85Z',red) +
        cut('M44 62H48V85Q46 88 44 88Z',garnet) +
        p('M36 62H50V70H36Z',sun) + l('M39 84H47',sun,2)) +
      c(43,42,26,sun) + c(43,42,21,ice) +
      cut('M28 54Q46 62 62 38Q66 53 49 61Q37 65 28 54Z',aqua) +
      l('M34 36L53 32M34 44L55 39M37 51L49 48',ink,3.2) +
      l('M26 42Q26 31 38 26',cream,3) + s(60,25,6) + s(78,40,5),
    42: p('M45 73L48 25H52L55 73Z',sun) +
      p('M32 78L36 72L47 66H53L64 72L68 78Z',sun) +
      cut('M36 76L46 70L49 68H53L59 76Z',ochre) + l('M38 74H57',light,1.8) +
      p('M20 33Q31 33 38 27L50 23L62 27Q69 33 80 33L78 38Q68 38 60 33L50 30L40 33Q32 38 22 38Z',sun) +
      pan(26,35) + pan(74,35) + p('M42 26L50 15L58 26L50 36Z',sun) +
      p('M46 26L50 20L54 26L50 31Z',jade,ink,1.6) + s(36,20,4) + s(65,20,4),
    43: g('rotate(-25 50 50) scale(.95) translate(2.63 2.63)',
      koi(cream,sun,red) + turn(180,50,50,koi(aqua,sea,jade))) +
      s(76,26,5) + s(24,74,5),
    44: g('rotate(-42 50 50)',
      p('M41 11H59V87H41Z',sun) + cut('M53 12H58V86H53Z',ochre) +
      series(Array.from({length:10},(_,i)=>18+i*7),(y,i)=>l(`M42 ${y}h${i%2?6:10}`,ink,1.8)) +
      c(52,19,2.6,cream,ink,1.4)) +
      l('M22 66Q50 90 78 66',ice,2) +
      mirror(p('M44 30L50 32L30 69L23 75L23 66Z',silk) +
        cut('M45 35L26 68L29 67L48 34Z',sea) +
        l('M24 63L31 67',ink,2)) +
      p('M32 50H68V55H32Z',jade) + p('M47 47H53V59H47Z',aqua) +
      p('M46 28V15H54V28Z',red) + c(50,30,9,sun) + c(50,30,4.2,sea) +
      s(25,31,5) + s(75,35,5),
    45: g('translate(5 5) scale(.9) rotate(12 50 50)',
      p('M23 23H76L70 74H21Q30 56 23 23Z',cream) +
      cut('M61 25L75 26L69 73H24Q59 67 61 25Z',blush) +
      p('M14 22H83V28H14ZM17 70H79V76H17Z',ochre) +
      p('M20 18H76Q83 25 76 31H20Q14 25 20 18ZM22 67H74Q80 74 74 80H22Q17 73 22 67Z',sun) +
      l('M25 22H72M26 71H69',cream,2.5) +
      l('M31 37V51M31 55V61M40 37V44M40 48V61M49 37V42M49 47V58M58 37V50M58 55V61M67 37V44',ink,2.3) +
      l('M63 43C58 32 38 31 36 46C34 64 59 65 64 51Q67 40 57 38',red,3.6) +
      p('M61 57H69V65H61Z',garnet,red,1.4)) + s(74,28,5),
    46: mirror(l('M50 25V15M36 27L32 19M23 34L17 28',sun,3.6)) +
      p('M11 51Q49 6 89 51Q50 95 11 51Z',cream) +
      cut('M15 51Q45 74 85 51Q50 89 15 51Z',ice) +
      c(50,51,21,teal) + c(50,51,17,aqua,'none') +
      cut('M33 49Q47 34 66 51Q62 30 44 35Q35 39 33 49Z',sea) +
      c(50,51,13,ink) + s(50,51,13,light) + s(60,40,6) + dot(41,59,2) +
      l('M13 49Q50 9 87 49',sun,2.2) + s(50,81,4),
    47: turn(-45,50,50,sword) + turn(45,50,50,sword) +
      s(51,24,6) + s(19,49,4) + s(80,50,4) + s(50,72,4),
    48: g('translate(0 -3)',
      p('M50 82L12 44L21 33L34 26L50 24L66 26L79 33L88 44Z',red) +
      series([[12,44,21,33],[21,33,34,26],[34,26,50,24],[50,24,66,26],[66,26,79,33],[79,33,88,44]],
        ([x,y,u,v],i)=>cut(`M50 82L${x} ${y}L${u} ${v}Z`,[garnet,red,pink,red,garnet,red][i])) +
      p('M18 50Q48 15 82 50L67 65Q50 50 33 65Z',light) +
      p('M29 58L45 40L55 52L61 44L71 59Q50 49 31 61Z',jade,teal,1.5) +
      c(58,41,4,red,'none') +
      series([[13,44],[21,33],[34,26],[50,25],[66,26],[79,33],[87,44]],([x,y])=>
        l(`M${x} ${y}L50 81`,ochre,1.3)) +
      mirror(l('M13 44L50 82',ink,5.6) + l('M13 44L50 82',sun,2.6)) +
      c(50,80,5,sun) + dot(50,80,2,garnet)) + s(29,26,5),
    49: p('M12 42L29 21H71L88 42L50 82Z',aqua) +
      cut('M13 42H33L50 80Z',sea) + cut('M50 80L66 42H86Z',violet) +
      cut('M66 42L50 80V42Z',sea) + cut('M15 40L29 23L33 42Z',ice) +
      cut('M29 22L50 22L33 42Z',aqua) + cut('M33 42L50 22L66 42Z',ice) +
      cut('M66 42L70 23L86 41Z',lilac) +
      l('M14 42H86M29 22L33 42L50 80L66 42L71 22M33 42L50 22L66 42',ink,1.9) +
      l('M40 47L46 62M22 36L28 29M39 38L50 26',cream,2.7) +
      s(68,27,10) + s(22,60,5) + s(76,63,4),
    50: series([-75,75,-50,50,-25,25,0],a=>plume(a,1-Math.abs(a)*.005)) +
      p('M32 76Q29 68 38 62Q49 53 52 49L60 56Q59 77 45 81Z',aqua) +
      cut('M34 75Q50 74 54 55L58 57Q55 76 45 80Z',sea) +
      p('M42 68Q30 57 25 68Q23 76 42 68Z',jade) +
      p('M52 52L46 42L56 47L62 40L60 51Z',sun) +
      p('M58 49Q70 49 70 58L77 60L67 64L56 61L52 56Z',aqua) +
      c(62,55,2.8,ink) + dot(61,54,1) + l('M70 58L68 62',ink,1.4),
    51: fit(.94, p('M16 66L28 57L69 26L85 26V48L51 77H16Z',indigo) +
      cut('M69 40L76 41V54L51 76H23Z',sea) +
      series([[16,66],[31,55],[46,44],[61,33]],([x,y],i)=>
        g(`translate(${x} ${y})`,p('M0 0L9-7H24L15 0Z',light) +
          p('M0 0H15V11H0Z',[sea,aqua,jade,sun][i]) + p('M15 0L24-7V4L15 11Z',teal) +
          l('M2 2H11',cream,1.6))) +
      p('M20 43L40 23L33 22L51 16L47 35L44 28L24 49Z',sun) +
      l('M25 41L39 27',cream,1.8) + s(66,19,5) + s(21,30,4)),
    52: c(39,34,13,sun) + cut('M27 34Q39 39 51 33Q39 57 27 34Z',ochre) +
      l('M39 14V18M24 21L28 25M54 21L50 25',light,2.2) +
      g('translate(6 0) scale(.88 1)', peak(61,73,1,sea) + peak(40,74,.75,teal) + peak(26,74,.5,jade)) +
      l('M18 74H82M35 79H60',ice,2) + s(76,39,5),
    53: p('M38 56Q16 39 13 51Q13 62 32 67ZM61 57Q81 38 86 50Q87 64 66 67Z',sun) +
      p('M28 64Q20 45 33 34L44 29Q34 23 40 18Q47 16 50 26Q56 13 62 20Q65 26 57 29Q82 35 71 63Z',sun) +
      cut('M34 56Q35 41 49 43Q65 42 67 59L50 72Z',light) +
      l('M31 44Q33 37 41 35',cream,2.4) +
      mirror(c(39,46,4,ink) + dot(38,45,1.6) + e(34,52,4,2,pink,'none')) +
      p('M43 51L50 46L57 51L50 56Z',ochre) +
      p('M24 55L36 62L43 55L51 64L62 56L69 62L76 54Q76 82 50 82Q24 82 24 55Z',cream) +
      cut('M30 71Q61 78 74 59Q71 80 51 81Q37 81 30 71Z',aqua) +
      p('M21 38L15 34L22 29ZM69 28L77 21L81 31Z',ice) + s(76,40,4),
    54: g('rotate(14 50 50)',
      p('M39 26V14H61V26Z',sun) +
      p('M28 24Q28 21 31 21H69Q72 21 72 24V79Q72 82 69 82H31Q28 82 28 79Z',ice) +
      p('M33 26H67V77H33Z',teal) +
      series([29,41,53,65],y=>g(`translate(0 ${y})`,
        cut('M36 0H64V9H36Z',jade) + cut('M36 0H40V9H36Z',mint))) +
      p('M54 24L30 54H47L41 76L71 42H54L62 24Z',sun) +
      cut('M55 26L35 52L49 52L44 50L57 26Z',cream)) +
      l('M23 44L15 39M23 53L13 54M77 50L87 44M77 58L87 62',sun,3) + s(71,26,5),
    55: p('M55 14C26 15 11 43 25 66Q46 96 79 64L84 53C57 71 32 39 55 14Z',sun) +
      cut('M21 48Q30 83 65 71L79 59Q63 69 45 57Q32 42 45 21Q21 33 21 48Z',light) +
      cut('M26 65Q59 85 81 57Q70 81 51 79Q34 78 26 65Z',ochre) +
      l('M25 46Q28 30 39 25',cream,3) +
      p('M66 19L71 32L84 35L73 43L75 55L64 48L52 53L56 40L47 30L60 31Z',aqua) +
      cut('M66 23L65 39L51 32L61 32Z',ice) +
      cut('M65 39L73 52L64 46L54 51Z',sea) +
      s(66,38,7) + s(18,59,4) + s(74,69,4) + s(49,84,3),
    56: p('M15 64H85V69H15Z',red) +
      series([23,39,55,71],x=>g(`translate(${x} 0)`,cut('M0 65V68H7L9 65Z',cream))) +
      p('M23 62H29V76H23ZM71 62H77V76H71Z',sun) +
      l('M68 33Q66 21 56 17M63 25L52 25M62 23L63 15M71 31Q78 27 75 20M75 25L79 24',ink,5) +
      l('M68 33Q66 21 56 17M63 25L52 25M62 23L63 15M71 31Q78 27 75 20M75 25L79 24',sun,2.4) +
      p('M35 48L26 55L15 52L13 56L28 61L42 52M54 48L64 58L78 56L79 52L68 52L63 42Z',ochre) +
      p('M31 45Q18 44 18 35L30 38Q36 31 46 35L56 34L59 32Q53 31 52 25Q60 24 63 30L70 28L78 33L86 34L84 40L72 41L61 48L74 47L83 51L80 55L72 52L59 56L52 49L41 50Q38 54 26 54L15 49L17 45L29 48Z',sun) +
      cut('M36 48Q53 50 65 35L69 39L60 46L51 47Z',cream) +
      c(72,34,2,ink,ink,1) + dot(37,39,2) + dot(42,42,1.5) + dot(46,39,1.7) +
      l('M82 35L84 36M17 45L15 49M79 54L81 51',ink,2.6) + s(32,24,6),
    57: p('M44 79L48 23L53 16L57 23L55 79Z',ochre) +
      l('M51 25L49 73',sun,2) +
      l('M37 78C74 59 26 61 42 44Q49 39 59 37Q71 34 65 24',ink,8) +
      l('M37 78C74 59 26 61 42 44Q49 39 59 37Q71 34 65 24',jade,4) +
      sprig(44,71,-64,1.13) + sprig(56,65,56,1.24) +
      sprig(43,53,-41,1.22) + sprig(58,39,70,.98) + sprig(43,38,-32,.94) +
      bloom(65,26,.53,cream,sun) + s(29,54,4) + s(68,68,4),
    58: mineral(-54,.66,jade,pine,mint) + mineral(49,.74,lilac,violet,silk) +
      mineral(14,1,aqua,sea,ice) + mineral(-18,.92,lilac,violet,silk) +
      mineral(3,.55,jade,pine,mint) +
      l('M29 77H71M40 81H60',ice,2.3) + s(59,39,6) + s(25,27,6) + s(76,31,5),
    59: mirror(p('M47 60Q30 27 18 53Q15 34 32 34Q46 35 49 53Z',aqua) +
        l('M23 41Q33 30 44 47',ice,2.6) +
        p('M45 52Q46 36 28 27Q47 25 50 43L50 53Z',sea) +
        p('M21 50Q14 61 21 61Q27 60 21 50Z',aqua,ink,1.4) +
        e(35,49,2.4,3.8,ice,ink,1.4)) +
      p('M49 49Q40 26 50 16Q61 27 51 49Z',aqua) + l('M50 22V33',ice,2) +
      p('M42 77Q49 62 46 51H54Q51 62 58 77Z',sun) +
      p('M35 52H65Q51 75 35 52Z',sun) + e(50,51,16,4,ice) +
      p('M20 65Q50 70 80 65Q75 80 50 80Q25 80 20 65Z',sun) +
      cut('M26 72Q50 77 74 72Q53 86 26 72Z',ochre) +
      l('M26 68Q50 73 73 68',cream,2) +
      mirror(l('M38 52L35 63M43 55L42 63M28 58L32 63',aqua,2.6)) +
      s(39,20,4) + s(73,29,5),
    60: p('M47 17H52V47H47Z',sun) +
      p('M51 17C66 11 68 24 79 22L75 29L81 36Q70 39 61 33L51 34Z',red) +
      cut('M53 29L61 29Q73 36 79 34Q75 39 61 32L53 33Z',garnet) +
      l('M55 20Q61 18 68 23',blush,2.2) + s(63,26,4) + c(49,16,3.3,sun,ink,1.6) +
      peak(49,81,.87,sea) + cloud(28,64,.86) + cloud(71,66,.79) +
      s(28,33,6) + s(77,46,4),
  }
}
