// Standalone emblems on a 100-unit artboard. Colors remain local to the motifs.
export default function motifs({p,c,e,l,g,s}) {
  const ink = '#172339', white = '#fffdf0', ivory = '#ffefbe', gold = '#ffce50', amber = '#ed841f'
  const coral = '#ff6349', red = '#bf3343', mint = '#86f9ce', jade = '#22c4ab', pine = '#087a7c'
  const ice = '#a4e9ff', blue = '#489cde', navy = '#36548e', wood = '#b76038', tan = '#eea662'
  const f = (d,fill) => p(d,fill,'none')
  const dot = (x,y,r,fill) => c(x,y,r,fill,'none')
  const flip = body => g('translate(100 0) scale(-1 1)',body)
  const repeat = (n,fn) => Array.from({length:n},(_,i)=>fn(i)).join('')
  const stud = (x,y,r=3) => c(x,y,r,gold,ink,1.6)+dot(x-r*.28,y-r*.3,r*.37,white)
  const heart = 'M50 66Q21 47 33 36Q41 29 50 39Q59 29 67 36Q79 47 50 66Z'
  const motifs = {}

  motifs[61] = g('rotate(-9 50 50)',
    p('M23 29H75L78 33V74Q78 79 73 79H27L22 75Z',blue)+
    p('M21 38H75V70Q75 75 70 75H25Q21 75 21 71Z',ivory)+
    f('M23 42H73V53L52 73H23Z',white)+
    p('M21 42V30Q21 25 26 25H70Q75 25 75 30V42Z',coral)+
    l('M26 29H69','#ffad7b',2.5)+
    [32,48,64].map(x=>c(x,33,3.2,ink)+l(`M${x} 32V21`,ink,7)+l(`M${x} 32V21`,gold,3.4)).join('')+
    p('M51 75Q60 64 57 56L75 51Q74 63 51 75Z',gold)+
    f('M59 59L71 54L58 67Z',white)+
    l('M32 56L39 63L51 50',ink,8)+l('M32 56L39 63L51 50',jade,4.4)
  )+s(77,66,7)

  motifs[62] =
    l('M13 45C17 21 62 9 80 39M85 56Q83 71 63 79',ice,2.3)+
    l('M19 36Q38 13 66 23M78 72Q66 82 42 82',white,1.4)+
    g('rotate(-21 50 50)',
      p('M15 63Q11 59 17 52L41 28Q50 19 59 28L83 52Q90 61 81 66Q77 69 70 64L50 50L29 65Q20 71 15 63Z',amber)+
      f('M15 58L42 29Q50 21 58 29L85 57Q82 65 74 60L50 43L26 61Q19 66 15 58Z',gold)+
      l('M20 53L44 30Q50 25 55 30L79 52',ivory,2.6)+
      [x=>x,flip].map(t=>t(p('M25 44L37 59L31 63L20 49Z',coral,ink,1.6)+l('M29 40L42 55',ink,2.6))).join('')+
      c(50,35,6.8,pine)+s(50,35,5.2)
    )+s(24,76,6)+s(76,25,5)

  motifs[63] =
    p('M14 44Q32 34 38 18Q45 28 37 44Q51 23 76 22L67 28L78 27L62 36L71 34Q62 44 51 47Q62 45 67 53L79 57L66 60Q55 66 39 56L15 61L28 50L14 44Z',blue)+
    f('M35 27Q37 39 28 45L21 44ZM46 38Q57 26 71 23L60 30L65 30Z',ice)+
    f('M30 49Q48 51 56 48L61 58Q47 61 30 49Z',white)+
    f('M56 51L69 57L59 60Z',coral)+dot(60,52,2,ink)+dot(60,51,0.9,white)+
    l('M65 50L78 65M75 61L82 60',ink,4)+l('M65 50L78 65M75 61L82 60',tan,2)+
    p('M65 55L78 57L66 60Z',gold,ink,1.4)+
    e(54,71,17,7.4,wood)+e(47,69,4,6,ivory)+e(58,69,5,7,ice)+
    p('M29 68Q51 75 76 66Q69 82 50 82Q38 82 29 68Z',tan)+
    l('M36 71L55 79M42 79L69 71M57 79L71 73',wood,2.2)+s(81,42,5)

  motifs[64] =
    p('M26 39Q30 49 23 61L15 68L29 69L26 77L43 72L57 82L67 72L80 71L73 61L71 39Z',wood)+
    f('M32 48L47 51L40 69L31 72ZM54 48L66 45L62 65L57 75L52 71Z',tan)+
    l('M32 54L27 65M49 56L47 68M66 51L69 63','#6f3930',2.5)+
    p('M59 29Q58 14 74 20Q75 31 59 29Z',mint)+p('M57 29Q48 30 48 18Q59 18 57 29Z',jade)+
    l('M54 38Q58 25 71 21',ink,2.4)+
    e(46,38,27,15,tan)+e(46,38,23,11,ivory,wood,2)+
    l('M44 37Q52 34 53 38C55 44 34 43 35 38C36 30 61 32 61 38Q61 45 45 46M25 35L32 37M67 41L61 40',wood,1.9)+
    s(77,57,5)

  motifs[65] =
    p('M18 49L29 25L55 14L75 28L82 55L64 78L39 84L21 68Z',amber)+
    f('M18 49L29 25L55 14L42 31L72 29L58 18L74 29L68 45L37 69L39 82L22 67Z',gold)+
    f('M40 82L58 70L80 55L64 77Z','#cc4732')+
    p('M26 47L42 31L68 28L74 54L58 70L37 69Z','#ffe773','#bd5c26',1.5)+
    p('M40 61Q24 43 64 35Q67 63 40 61Z',jade)+
    f('M39 59L62 37Q37 43 39 59Z',mint)+
    l('M35 65L58 42M46 54V47M49 51H56',pine,2)+
    l('M25 40L32 28L48 21',white,3)+dot(68,56,2.7,white)+dot(63,61,1.6,white)+s(74,32,7)

  motifs[66] = g('translate(4 3) scale(.92)',
    p('M14 31L50 37L86 31V73L58 76L54 79H46L42 76L14 73Z',coral)+
    [x=>x,flip].map(t=>t(
      p('M18 27Q34 23 50 33V74Q38 67 18 69Z',ivory)+
      f('M20 29Q34 26 45 32V68Q34 63 20 65Z',white)+
      l('M25 39Q33 38 42 42M25 46Q33 45 42 49M25 53Q33 52 39 55','#ba8656',2)
    )).join('')+
    p('M53 29Q56 21 65 21H76Q70 23 70 31V61L63 54L56 62V32Q56 29 53 29Z',red)+
    f('M58 32Q59 25 66 24H69L67 32V54L63 50L58 55Z',coral)+
    s(63,39,5.7)+s(33,22,5))

  motifs[67] =
    p('M18 47V39Q18 24 34 24H66Q82 24 82 39V47L79 51V73Q79 77 75 77H25Q21 77 21 73V51Z',wood)+
    f('M21 45V37Q21 27 34 27H66Q79 27 79 37V44ZM24 52H76V69H24Z',coral)+
    l('M24 37H77M27 60H73M27 68H73',red,2.6)+
    l('M27 31H73','#ffb37a',3)+
    [x=>x,flip].map(t=>t(
      p('M26 76V38Q26 25 35 24H43Q34 26 34 38V76Z',gold)+
      l('M29 40Q28 30 34 27',white,2)+stud(30,68,2.3)
    )).join('')+
    p('M18 45H82V53H18Z',gold)+l('M21 48H79',ivory,1.8)+
    p('M40 44L50 40L60 44V57L50 64L40 57Z',amber)+
    f('M43 46L50 43L57 46V55L50 60L43 55Z',gold)+dot(50,50,3.4,ink)+f('M48 50H52L53 57H47Z',ink)+
    s(75,26,7)

  motifs[68] = g('rotate(-29 50 50)',
    e(50,50,39,10,amber)+e(50,50,35,6,ink)+c(50,50,24,blue)+
    f('M28 45Q35 19 61 30Q74 40 65 58Q46 78 28 54Z',ice)+
    f('M28 43Q43 52 71 42L72 49Q49 58 28 49ZM38 31Q53 36 64 33L67 36Q50 42 33 36Z',jade)+
    f('M31 63Q52 69 72 54Q68 68 54 72Q39 74 31 63Z',navy)+
    l('M37 36Q45 28 54 30',white,3.1)+
    p('M11 50Q13 61 50 62Q87 61 89 50L85 49Q81 56 50 56Q19 56 15 49Z',gold)+
    l('M29 57Q49 61 72 57',white,2)+c(76,57,5.3,coral)+dot(75,55,1.9,ivory)
  )+s(24,31,5)+s(73,22,6)+s(70,72,4)

  const branch = (y,w,h) => g(`translate(50 ${y}) scale(${w/60} ${h/36})`,
    p('M0 -1Q-9 17 -30 30Q0 43 30 30Q11 16 0 -1Z',pine)+
    f('M0 7Q-9 19 -25 29Q1 36 17 28L5 14Z',jade)+
    p('M0 -1Q-7 10 -22 23Q-16 27 -10 22Q-8 32 3 23Q11 28 13 21L22 23Q7 10 0 -1Z',white)+
    f('M0 4L16 20L10 18L5 21L0 18L-7 23Z',ice)
  )
  motifs[69] =
    e(50,77,23,5,ice)+p('M44 60H56V78H44Z',wood)+
    branch(37,62,35)+branch(25,51,32)+branch(13,36,30)+
    s(24,35,6,ice)+s(74,47,5)+dot(69,28,2,white)+dot(18,53,1.7,ice)

  motifs[70] =
    f('M41 34L17 28L12 44L41 38ZM59 34L83 28L88 44L59 38Z',gold)+
    f('M41 35L15 34L14 39L41 37ZM59 35L85 34L86 39L59 37Z',white)+
    p('M42 40H58L66 77H34Z',white)+f('M41 46H59L62 58H38ZM37 66L64 60L65 69L36 75Z',coral)+
    f('M53 42H57L64 73H57Z','#66255866')+
    p('M40 28H60V42H40Z',gold)+l('M47 30V39M54 30V39',white,3)+
    stud(50,18,3.5)+p('M34 29L50 19L66 29Z',coral)+p('M35 40H65V45H35Z',gold)+
    p('M19 66Q26 75 35 69Q42 64 50 70Q58 75 65 68Q74 61 81 68Q74 80 54 80Q31 82 19 66Z',blue)+
    l('M26 71Q31 75 38 71Q44 68 50 73Q57 78 68 70Q73 66 78 68',ice,3)

  motifs[71] =
    g('rotate(-8 43 55)',
      p('M24 30H64V77H24Z',tan)+p('M20 26H61V74H20Z',ivory)+
      f('M23 29H57V56L42 70H23Z',white)+
      l('M27 36H44M27 43H39M27 50H36','#bc7b54',2.7)+
      l('M27 66Q36 56 34 63T43 63Q41 60 44 59',navy,2)
    )+
    p('M45 59L46 42L52 36L52 43L55 31Q65 20 77 22Q79 31 75 40L66 44L72 45L65 51L57 51L61 54L51 59Z',jade)+
    f('M48 53L48 44L51 40L51 48L57 33L65 27L75 24L73 30Z',mint)+
    l('M40 65L48 56Q58 42 73 28',ink,3.7)+l('M41 64L49 55Q59 41 73 28',gold,1.9)+
    c(70,66,9,red)+c(70,65,6.2,coral,ink,1.4)+s(70,65,4.8)

  motifs[72] =
    l('M45 22Q55 15 66 20C83 27 73 41 65 46Q59 49 58 57L58 62C58 86 23 81 34 56',ink,9)+
    l('M45 22Q55 15 66 20C83 27 73 41 65 46Q59 49 58 57L58 62C58 86 23 81 34 56',gold,5)+
    l('M48 21Q64 12 72 27M56 66Q52 80 40 74',white,1.9)+
    p('M26 59L39 48L38 65L34 60Z',gold,ink,1.6)+stud(45,22,4)+
    g('rotate(16 39 39)',
      p('M27 39L17 31L16 47L27 42Q43 56 58 38Q44 22 27 39Z',coral)+
      f('M29 40Q41 49 55 38Q46 53 29 40Z',ivory)+
      l('M46 32Q41 39 46 46',red,2.3)+dot(50,37,2,ink)+
      f('M35 38L44 40L36 43Z',gold)
    )+dot(75,58,3.2,ice)+dot(78,50,1.8,white)+dot(69,66,2.2,ice)

  motifs[73] = g('rotate(34 50 50)',
    p('M45 58H55L54 75L57 81Q50 89 43 81L46 75Z',amber)+
    l('M49 62V78',gold,3.6)+
    e(50,39,25,26,amber)+e(50,38,24,25,gold)+
    e(50,38,19,20,blue)+
    f('M33 40Q31 19 51 20Q64 20 66 31Q62 51 39 52Z',ice)+
    f('M34 43L53 20L59 22L36 48ZM41 52L64 26L65 29L44 54Z',white)+
    stud(50,63,4.4)+dot(50,63,2.3,pine)+
    l('M30 29Q35 16 50 16',white,2.6)+l('M45 80H55',ink,1.7)
  )+s(29,34,7)+s(75,51,5)

  motifs[74] =
    l('M18 34Q25 46 42 37M57 37L66 33C83 26 64 19 69 32Q72 39 83 36',ink,8.8)+
    l('M18 34Q25 46 42 37M57 37L66 33C83 26 64 19 69 32Q72 39 83 36',tan,5.4)+
    l('M25 37L23 40M32 38L31 43M38 37L37 41M65 30L67 34M71 28L74 32M79 34L79 38',wood,2)+
    [x=>x,flip].map((t,i)=>t(
      p('M30 19Q42 27 54 49L64 61L57 65L45 51Z',ice)+
      f('M35 27L51 50L47 50Z',white)+
      e(65,69,11,12,i?coral:gold)+e(65,69,5.2,6.1,navy,ink,1.8)+
      l('M60 62Q67 57 72 65',ivory,2.2)
    )).join('')+stud(50,51,4.7)+
    l('M50 17V25M43 20L46 26M57 20L54 26',gold,2.4)

  motifs[75] =
    p('M43 16H57V22H54V31H46V22H43Z',gold)+l('M45 19H55',white,1.6)+
    g('rotate(39 50 52)',p('M45 17H55V27H45Z',coral))+
    c(50,53,29,amber)+c(50,51,28,gold)+c(50,51,23,white)+
    f('M50 51V30Q64 30 70 44Z',jade)+
    repeat(12,i=>g(`rotate(${i*30} 50 51)`,l('M50 31V'+(i%3?'33':'35'),navy,i%3?1.8:2.8)))+
    p('M44 56L47 49L69 42L52 54Z',coral,ink,1.5)+stud(50,51,3.9)+
    l('M28 39Q32 30 44 27',white,2.3)+s(76,69,6)

  motifs[76] =
    p('M35 63L26 81L34 83L46 65L57 84L65 80L54 61Z',tan)+
    c(45,51,29,wood)+c(43,49,28,coral)+c(43,49,22,white,red,1.5)+
    c(43,49,16,coral,red,1.5)+c(43,49,10,white,red,1.5)+dot(43,49,5,red)+
    p('M43 49L55 33L61 41Z',gold)+
    l('M56 38L74 24',ink,7.5)+l('M56 38L74 24',gold,3.7)+
    p('M63 32L65 21L74 19L76 24L80 27L74 33Z',jade)+
    l('M64 32L76 23',ink,1.7)+l('M67 24L72 22',mint,2.4)+
    s(32,37,5.2)+s(77,52,6)

  motifs[77] = g('rotate(13 50 50)',
    p('M31 23H73V80H30Q23 80 23 73V26Z',pine)+
    p('M31 65H71V76H31Q22 76 25 69Z',ivory)+l('M32 72H65',tan,1.6)+
    p('M31 19H73V67H30Q24 67 23 73V26Q23 19 31 19Z',jade)+
    f('M34 21H70L34 58Z',mint)+
    l('M30 20V66',pine,3.8)+
    p('M39 26H66V60H39Z',pine,gold,2)+l('M44 32H61M44 37H57',ivory,2.4)+
    p('M23 43H74V54H23Z',red)+l('M25 46H71',coral,3.2)+
    p('M50 40L59 49L50 58L41 49Z',gold)+dot(50,49,3.7,coral)+dot(49,48,1.7,white)+
    p('M55 71H65V84L60 80L55 84Z',coral)
  )

  motifs[78] =
    p('M14 51L50 30L86 51V59L50 82L14 59Z',wood)+
    p('M14 51L50 29L86 51L50 74Z',gold)+
    f('M20 51L50 33L80 51L50 70Z',ivory)+
    [x=>x,flip].map(t=>t(l('M20 51L50 70M27 47L57 65M35 42L65 61M43 37L73 56M50 33L80 51',wood,1.45))).join('')+
    [[36,42],[57,55],[43,56]].map(([x,y],i)=>
      e(x,y,7,5,ink)+e(x,y-2.5,7,4.7,i===1?white:navy,ink,1.8)+
      l(`M${x-4} ${y-4}l3 -1`,i===1?ice:white,1.7)
    ).join('')+
    e(56,32,11,7,tan)+e(56,28,11,7,white)+
    l('M49 27Q51 24 57 24',ivory,2.8)+
    s(70,24,5.3)+s(34,30,4)

  motifs[79] = g('rotate(-21 50 50)',
    p('M28 55L38 18Q50 26 45 42L39 57Z',ice)+
    f('M32 48L39 22L42 28L36 49Z',white)+
    p('M29 53L22 23L28 19L31 27L35 27L34 34L38 38L37 56Z',blue)+
    p('M61 57L75 32L83 35L81 43L76 41L73 46L78 49L68 59Z',ice)+
    p('M32 62L43 80H50L48 72L54 69L41 59Z',blue)+
    c(74,64,7,'none',white,3)+
    p('M30 48H69Q80 48 80 60Q80 72 68 72H30Q17 72 17 60Q17 48 30 48Z',red)+
    f('M30 50H68Q78 50 76 61Q74 66 65 66H29Q19 66 20 59Q20 50 30 50Z',coral)+
    l('M29 53H63','#ffaa83',2.5)+stud(29,60,4.3)+stud(67,60,4.3)+s(48,59,8)
  )

  // Interlocking timber beams, each with a visible end grain.
  motifs[80] =
    p('M19 38L62 15L79 24V43L36 67L19 57Z',wood)+
    p('M19 38L62 15L79 24L36 48Z',tan)+p('M19 38L36 48V67L19 57Z',gold)+
    l('M24 46L31 50V57L24 53Z',amber,1.7)+
    p('M21 54L38 44L48 49V56L56 61L64 57L80 66L62 77Z',ivory)+
    p('M21 54L62 77V87L21 64Z',amber)+p('M62 77L80 66V76L62 87Z',wood)+
    p('M37 30L53 21L67 29V46L60 50V57L53 61L37 52Z',coral)+
    p('M37 30L53 21L67 29L52 38Z',ivory)+
    p('M52 38L67 29V46L60 50V57L52 61Z',red)+
    l('M41 38V49L47 52M26 60L54 76',gold,2)+
    p('M71 46L82 52V61L72 67L60 60V51Z',jade)+
    p('M60 51L71 46L82 52L72 58Z',mint)+l('M72 58V67',ink,1.8)+s(28,30,5)

  const hand =
    p('M18 62L31 53L36 48Q40 45 43 51L50 51Q55 52 53 57Q56 60 52 63Q54 68 48 69L39 68L29 75Z',tan)+
    f('M25 60L37 49Q39 47 41 52L49 53Q52 53 51 56L38 58L34 65Z',ivory)+
    l('M44 57H52M45 63H52',wood,1.9)+
    p('M18 59L27 54L38 69L29 76Z',jade)+l('M24 58L34 71',gold,3)
  motifs[81] =
    p('M40 40H60L54 81H46Z',wood)+l('M49 47V78',gold,3.4)+
    g('translate(0 7)',hand)+g('translate(0 -6)',flip(hand))+
    p('M38 40Q25 32 36 20Q37 29 42 28Q41 19 53 11Q52 20 60 23L64 18Q74 32 61 40Z',coral)+
    f('M42 39Q36 33 43 27L46 32L52 20Q52 27 59 30L63 27Q65 36 58 39Z',gold)+
    f('M46 39Q46 35 52 29Q58 37 54 39Z',white)+
    p('M34 38H66L58 49H42Z',gold)+l('M39 41H60',white,2.3)+
    l('M26 39L21 35M73 31L79 27',gold,2.4)

  const bird = (back,wing,belly) =>
    p('M34 62L24 74L23 66L14 67L23 54Z',wing)+
    p('M24 52Q18 31 35 30Q47 29 47 45Q54 61 39 65Q25 69 24 52Z',back)+
    f('M30 57Q31 47 45 44Q51 61 39 63Q32 64 30 57Z',belly)+
    p('M32 43Q38 58 19 58Q20 46 32 43Z',wing,ink,1.7)+
    l('M28 48L24 54',belly,1.7)+
    p('M45 39L51 42L45 45Z',gold,ink,1.6)+
    dot(39,39,3.3,ink)+dot(40,38,1,white)+dot(40,45,2,coral)+
    l('M35 65V69M40 65V69',gold,2.2)
  motifs[82] =
    l('M21 70Q45 67 77 71',ink,7)+l('M21 70Q45 67 77 71',tan,3.5)+
    bird(ice,blue,white)+flip(bird(gold,amber,ivory))+
    g('translate(29 3) scale(.42)',p(heart,coral,ink,4))+
    s(70,23,4.3)+s(24,26,3.6)

  motifs[83] =
    p('M63 26Q40 15 24 29Q9 44 28 56L23 70L41 61Q61 63 69 49Q77 34 63 26Z',jade)+
    f('M61 27Q39 18 25 31Q12 44 33 54L31 61L43 54Q64 55 68 40Q69 31 61 27Z',mint)+
    [31,42,53].map(x=>dot(x,40,3.6,pine)).join('')+
    p('M76 79L63 74Q45 76 39 64Q32 48 53 43Q77 36 84 54Q87 63 74 69Z',amber)+
    f('M75 76L63 70Q44 71 41 59Q40 46 57 44Q77 42 81 55Q83 63 72 67Z',gold)+
    l('M50 56L58 63L71 51',ink,6.5)+l('M50 56L58 63L71 51',white,3.5)+
    s(74,31,6)

  const can =
    p('M16 35L35 43V65L16 57Q11 49 16 35Z',blue)+
    f('M17 37L35 45V51L15 45Z',ice)+
    l('M22 39Q18 47 21 58M27 41Q23 50 26 60',navy,1.7)+
    e(35,54,7.6,11.7,gold)+e(35,54,4.6,8.6,navy,ink,1.6)+
    dot(38,55,2.3,coral)
  motifs[84] =
    g('rotate(-17 50 50)',
      can+flip(can)+
      l('M37 54C38 85 64 52 50 52S62 85 63 54',ink,6.1)+
      l('M37 54C38 85 64 52 50 52S62 85 63 54',coral,3.6)
    )+
    l('M30 31L36 35M40 23L43 32M52 21L50 31',gold,3.2)+s(76,62,5)

  const oar = (blade,lit) =>
    g('rotate(40 50 50)',
      p('M47 12H53V62H47Z',tan)+l('M49 12V61',ivory,1.6)+
      p('M44 11H56V16H44Z',gold)+
      p('M47 57H53L60 68L58 87Q50 91 42 87L40 68Z',blade)+
      f('M47 61L50 60V88L44 86L42 69Z',lit)+
      l('M42 73L50 78L58 73M42 80L50 85L58 80',ivory,2.6)
    )
  motifs[85] =
    l('M14 49Q20 43 28 49M72 49Q80 43 86 49M40 76Q50 69 60 76',ice,2.3)+
    oar(pine,jade)+flip(oar(red,coral))+
    c(50,50,8,gold)+s(50,50,6,white)+
    p('M50 15L57 24L50 33L43 24Z',gold)+f('M50 18V28L45 24Z',white)

  const halfJade = (body,shine,edge) =>
    p('M48 24V38Q37 38 37 49Q37 60 48 60V74Q18 74 18 49Q18 25 48 24Z',body)+
    f('M46 26Q23 27 20 46Q23 63 33 63Q43 64 46 71L46 62Q35 61 35 49Q35 40 46 36Z',shine)+
    l('M24 45Q27 33 39 31',white,2.5)+
    l('M26 54Q27 59 31 58Q34 56 31 54M33 66L41 68',edge,2.1)+
    c(42,32,2.7,edge,ink,1.5)
  motifs[86] =
    l('M42 31Q29 12 46 17L50 22L54 17Q71 12 58 31M41 70Q42 78 50 76Q58 78 59 70M50 73V85M47 78L43 84M53 78L57 84',red,5.6)+
    l('M42 31Q29 12 46 17L50 22L54 17Q71 12 58 31M50 73V84',coral,2.5)+
    halfJade(jade,mint,pine)+flip(halfJade(gold,ivory,amber))+
    stud(50,20,4.6)+stud(50,76,4.4)+s(50,49,8.8)

  const palm = (skin,light,sleeve,shade) =>
    p('M27 63Q30 56 24 47L18 37Q21 30 26 36L32 42V25Q35 21 38 25V21Q42 17 44 23Q49 19 50 28V50Q50 57 43 65L41 71Z',skin)+
    f('M31 60Q34 53 27 45L24 37L33 46L35 31L47 30V48Q46 55 39 59Z',light)+
    l('M38 26V39M44 24V38M32 43Q40 46 38 52',shade,1.9)+
    p('M26 58L45 66L37 80L18 69Z',sleeve)+
    l('M25 62L41 69',ivory,3.2)+dot(35,73,1.8,gold)
  motifs[87] =
    palm('#ffc27a',ivory,jade,wood)+flip(palm('#d78354','#ffb86b',blue,'#99472e'))+
    l('M50 16V12M36 19L31 16M64 19L69 16',gold,3.2)+
    s(50,49,8.7)+s(18,51,4.5)+s(82,51,4.5)

  motifs[88] =
    p('M18 41L46 21Q50 18 54 21L82 41V73H18Z',gold)+
    p('M20 42L50 25L80 42L50 66Z',amber,ink,1.6)+
    p('M28 29H72V68H28Z',white)+
    g('translate(9 4) scale(.82)',p(heart,red)+f('M50 60Q29 45 35 38Q42 32 50 43Q58 32 65 38Q71 45 50 60Z',coral)+l('M37 43Q37 39 41 39',white,2.9))+
    p('M18 41L50 63L82 41V72Q82 76 78 76H22Q18 76 18 72Z',gold)+
    p('M20 74L46 55Q50 52 54 55L80 74Q80 76 77 76H23Q20 76 20 74Z',ivory)+
    stud(50,65,4.9)+s(73,27,7)+s(23,31,4.4)

  motifs[89] =
    p('M14 64L27 34L43 64Z',pine)+p('M60 64L74 31L86 64Z',jade)+
    l('M42 33V14',gold,2.9)+p('M42 14L63 20L42 26Z',coral)+
    p('M19 74L42 27L64 39L83 66L60 76Z',red)+
    f('M44 30L62 40L80 65L62 69Z',coral)+
    l('M53 37L68 65','#ffab79',2.8)+
    p('M19 74L42 27L61 76Z',gold)+
    p('M29 72L42 43L52 74Z',navy)+
    f('M43 51L44 72L50 73Z',amber)+
    l('M26 62L18 68M61 59L80 72',ivory,2.4)+
    stud(18,68,2.6)+stud(79,72,2.6)+s(69,22,5)

  motifs[90] =
    c(50,50,29,'none',blue,1.5)+
    g('rotate(32 50 50)',e(50,50,38,17,'none',ice,1.4))+
    l('M16 56L31 39L48 49L57 28L78 37L71 58L48 49L50 74L71 58',navy,6)+
    l('M16 56L31 39L48 49L57 28L78 37L71 58L48 49L50 74L71 58',ivory,2.5)+
    [[16,56],[31,39],[48,49],[57,28],[78,37],[71,58],[50,74]].map(([x,y],i)=>{
      const r = i===2 ? 10 : i%2 ? 6.2 : 5.2
      return c(x,y,r,i%2?jade:gold)+s(x,y,r*.95,white)
    }).join('')+s(36,21,5)+s(27,71,4.6)+s(80,64,3.4)

  return motifs
}
