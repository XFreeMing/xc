// node desktop/qa/battle-preview.cjs [2|3] [--squad|--skins|--fairies|--beasts|--evolution] (Node, sharp 0.35+, rustc)
// No Cargo build. Render the same 480x132 RGBA frames the game receives.
'use strict';
const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const { homedir } = require('node:os');

const bundled = path.join(homedir(), '.cache', 'codex-runtimes', 'codex-primary-runtime',
  'dependencies', 'node', 'node_modules', 'sharp');
const sharp = require(fs.existsSync(bundled) ? bundled : 'sharp');
const evolution = process.argv.includes('--evolution');
const beasts = evolution || process.argv.includes('--beasts');
const fairies = !beasts && process.argv.includes('--fairies');
const skins = !beasts && (fairies || process.argv.includes('--skins'));
const squad = beasts || skins || process.argv.includes('--squad');
const scale = Number(process.argv.slice(2).find(x => !x.startsWith('--')) ?? 2);
assert([2, 3].includes(scale), 'Choose integer scale 2 or 3');

const width = 480, height = 132, frameBytes = width * height * 4;
const delay = 40, beat = 940, intro = squad && !beasts ? 54 : 0, lead = 370 + intro * delay;
const count = evolution ? 185 : beasts ? 161 : 90 + intro;
const beats = [[0, 0], [1, 1], [2, 0]];
if (evolution) beats.splice(2,1,[0,0],[1,1],[0,0],[1,1],[2,0]);
else if (beasts) beats.push([0, 1], [1, 2], [2, 1]);
const flight = 75;
const orbit = 133;
const raw = { width, height: height * count, channels: 4 };
const name = evolution ? 'evolution' : beasts ? 'beasts' : fairies ? 'fairies' : skins ? 'skins' : squad ? 'squad' : 'battle';
const gifName = path.join(__dirname, name + '-preview.gif');
const sheetName = path.join(__dirname, name + '-keyframes.png');

function render() {
  const source = `
#![allow(dead_code, unused_imports)]
#[path = "../src/art.rs"] mod art;
#[path = "../src/armory.rs"] mod armory;
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut hands = [vec![0, 0, 0], vec![1, 1, 1]];
    let lineup: art::Lineup = [
        [Some([0,0,0,0,1,0,0,0]), Some([3,4,1,1,0,4,3,1]), Some([1,3,2,3,3,0,2,0]), Some([8,1,3,0,4,0,1,2])],
        [Some([2,1,2,1,3,1,3,1]), Some([5,0,0,4,2,1,2,0]), Some([7,8,4,0,0,5,4,2]), Some([6,3,3,3,0,1,1,1])]
    ];
    let elite = [vec![true, false, true], vec![false, true, true]];
    let beats = [${beats.map(([team, kind]) => `(${team}, ${kind})`).join(', ')}];
    let mut output = io::BufWriter::new(io::stdout().lock());
    for i in 0..${count} {
        // Sample each exposure at its midpoint. A 940 ms beat is 23.5 frames.
        let ms = i * ${delay} + ${delay / 2};
        let elapsed = ms - ${lead};
        let effect = if (0..${beat * beats.length}).contains(&elapsed) {
            let (team, kind) = beats[(elapsed / ${beat}) as usize];
            Some((team, kind, (elapsed % ${beat}) as f32 / ${beat}.0))
        } else { None };
        let t = ms as f32 / 1000.;
        let frame = if ${squad} {
            let n = if ${beasts} { 3 } else { (i as usize / 18).min(3) };
            hands[0].resize(n, 0);
            hands[1].resize(n, 1);
            if ${skins || beasts} {
                let styles: art::Styles = if ${evolution} {
                    let stage=1 + (elapsed.max(0)/${beat*2}).min(2) as u8;
                    let dragon=art::companion_form(9,stage);
                    let fox=art::companion_form(2,stage);
                    [[[1,1,dragon],[5,9,0],[1,12,0],[4,4,0]], [[5,10,fox],[6,6,0],[2,11,0],[5,15,0]]]
                } else if ${beasts} && elapsed >= ${beat*3} {
                    hands[0].fill(1);
                    hands[1].fill(2);
                    [[[3,3,11],[5,5,0],[3,8,0],[4,14,0]], [[6,6,12],[1,12,0],[7,7,0],[2,2,0]]]
                } else if ${beasts} {
                    [[[1,1,9],[5,9,0],[1,12,0],[4,4,0]], [[8,8,10],[6,6,0],[2,11,0],[5,15,0]]]
                } else if ${fairies} {
                    [[[5,9,1],[3,10,2],[5,14,6],[1,12,4]], [[7,16,8],[4,13,5],[2,11,3],[6,15,7]]]
                } else {
                    [[[8,8,0],[3,3,0],[5,5,0],[1,1,0]], [[7,7,0],[2,2,0],[4,4,0],[6,6,0]]]
                };
                art::styled_scene(t, &hands, &elite, effect, &lineup,&styles)
            } else {
                art::squad_scene(t, &hands, &elite, effect, &lineup)
            }
        } else {
            art::scene(t, &hands, &elite, effect)
        };
        assert_eq!(frame.len(), ${frameBytes});
        assert!(frame.chunks_exact(4).all(|p| p[3] == 255));
        output.write_all(&frame)?;
    }
    if ${evolution} {
        for id in [9,10,11,12,1,2,3,4,5,6,7,8] {
            for stage in 1..=3 {
                let form=art::companion_form(id,stage);
                output.write_all(&art::companion(form,0.17))?;
            }
        }
    } else if ${beasts} {
        for sample in 0..${flight} {
            for id in 9..=12 {
                output.write_all(&art::companion(id, sample as f32*0.04))?;
            }
        }
    } else if ${fairies} {
        for sample in 0..=${orbit} {
        for id in 9..=16u8 {
            let face=[[1,4,1,1,0,3,2,1],[2,0,0,0,0,0,4,1],[9,5,1,1,0,1,0,0],[6,1,1,0,0,3,0,0],
                [5,0,1,1,0,2,4,0],[2,3,2,3,0,0,3,1],[9,4,1,0,0,1,2,1],[2,8,1,1,0,3,2,1]][id as usize-9];
            let finish=[5,3,7,1,2,5,6,4][id as usize-9];
            let t=if sample==0 {0.} else {(sample-1) as f32*0.04+(id-9) as f32*0.16};
            output.write_all(&art::model(face, (id%2) as usize, [finish,id,id-8], 3, t))?;
            if sample==0 { output.write_all(&art::item_icon(1,id,0))?; }
        }
        }
    } else if ${skins} {
        for id in 0..9u8 {
            let face=lineup[(id%2) as usize][0].unwrap();
            output.write_all(&art::model(face, (id%2) as usize, [id,id,0], 1, 1.2))?;
            for k in 0..4 {
                output.write_all(&art::item_icon(usize::from(k==3),id,k%3))?;
            }
        }
    }
    output.flush()
}`;
  const scratch = fs.mkdtempSync(path.join(__dirname, 'battle-render-'));
  try {
    const exe = path.join(scratch, 'frames.exe');
    const build = spawnSync('rustc', ['--edition=2024', '-O', '-C', 'overflow-checks=yes',
      '--crate-name', 'frames', '-', '-o', exe], { cwd: __dirname, input: source, windowsHide: true });
    if (build.error) throw build.error;
    assert.equal(build.status, 0, build.stderr.toString());
    const totalBytes=count*frameBytes+(evolution ? 36*40*40*4 : beasts ? flight*4*40*40*4 : fairies ? 8*4*(80*64*(orbit+1)+40*40) : skins ? 9*4*(80*64+4*40*40):0);
    const run = spawnSync(exe, [], { cwd: scratch, windowsHide: true, maxBuffer: totalBytes + 4096 });
    if (run.error) throw run.error;
    assert.equal(run.status, 0, run.stderr.toString());
    assert.equal(run.stdout.length, totalBytes);
    return run.stdout;
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

async function contactSheet(frames) {
  // Use original colors so GIF artifacts stay identifiable.
  const panels = [];
  const gap = 3;
  const phases = beasts ? [0.34, 0.58] : [0.22, 0.38, 0.52, 0.70];
  const groups = beats.map((_, b) => phases.map(
    phase => Math.round((lead + (b + phase) * beat) / delay - 0.5)));
  if (intro) groups.unshift([5, 23, 41, 55]);
  for (const [b, group] of groups.entries()) {
    for (const i of group) {
      const row = Math.floor(panels.length / 2);
      panels.push({
        input: frames.subarray(i * frameBytes, (i + 1) * frameBytes),
        raw: { width, height, channels: 4 },
        left: panels.length % 2 * (width + gap),
        top: row * (height + gap) + b * gap
      });
    }
  }
  const layout = {
    width: 2 * width + gap, height: panels.length / 2 * (height+gap) + (groups.length - 2) * gap,
    channels: 4, background: '#231d35'
  };
  const { data, info } = await sharp({ create: layout }).composite(panels)
    .raw().toBuffer({ resolveWithObject: true });
  return sharp(data, { raw: info }).resize({ width: layout.width * 2, kernel: 'nearest' })
    .png({ compressionLevel: 9 }).toBuffer();
}

async function fittingRoom(data) {
  // Render a complete orbit on dark lacquer stands for the eight silk robes.
  const w = 352, h = 152;
  const row = Buffer.alloc(w*h*3);
  for(let y=0; y<h; y++) for(let x=0; x<w; x++){
    const cx=x%88-43, cy=y%76-38, u=cy-26;
    const light=Math.max(0,1-(cx*cx+cy*cy)/1980);
    let rgb=[28+light*38,22+light*27,54+light*44];
    if(cx*cx+u*u*36<810) rgb=[91,65,73];
    if(cx*cx+u*u*36<709) rgb=[206,148,89];
    if(cx*cx+u*u*36<578) rgb=[78,53,82];
    if(cx*cx+u*u*36<338) rgb=[35,21,42];
    row.set(rgb,(y*w+x)*3);
  }
  const bytes=Buffer.alloc(row.length*orbit);
  for(let i=0;i<orbit;i++) {
    row.copy(bytes,i*row.length);
    for(let j=0;j<8;j++){
      const left=(j%4)*88+5, top=Math.floor(j/4)*76+4;
      for(let y=0;y<64;y++) for(let x=0;x<80;x++){
        const src=(((i*8+j)*64+y)*80+x)*4;
        if(!data[src+3])continue;
        const dest=i*row.length+((top+y)*w+left+x)*3;
        bytes[dest]=data[src];bytes[dest+1]=data[src+1];bytes[dest+2]=data[src+2];
      }
    }
  }
  const png=await sharp(bytes,{raw:{width:w,height:h*orbit,channels:3}})
    .png({palette:true,colours:255,dither:0,effort:6,compressionLevel:1}).toBuffer();
  const {data:scaled,info}=await sharp(png).resize({width:w*3,kernel:'nearest'}).raw().toBuffer({resolveWithObject:true});
  const gif=await sharp(scaled,{raw:{...info,pageHeight:h*3}})
    .gif({delay:Array(orbit).fill(delay),loop:0,colours:256,dither:0,keepDuplicateFrames:true}).toBuffer();
  const meta=await sharp(gif,{animated:true}).metadata();
  assert.equal(meta.pages,orbit);
  assert.equal(meta.pageHeight,h*3);
  fs.writeFileSync(path.join(__dirname,'fairies-wardrobe.gif'),gif);
}

async function guardians(data) {
  const w=192, h=48, zoom=6;
  const bytes = Buffer.alloc(w*h*3*flight);
  for(let i=0;i<flight;i++) for(let j=0;j<4;j++) {
    for(let y=0;y<48;y++) for(let x=0;x<48;x++) {
      const dst=((i*h+y)*w+j*48+x)*3;
      const src=(((i*4+j)*40+y-4)*40+x-4)*4;
      if(x>=4&&x<44&&y>=4&&y<44&&data[src+3]) {
        bytes[dst]=data[src]; bytes[dst+1]=data[src+1]; bytes[dst+2]=data[src+2];
      } else {
        const l=Math.max(0,1-((x-24)**2+(y-24)**2)/600);
        bytes[dst]=28+l*38; bytes[dst+1]=22+l*27; bytes[dst+2]=54+l*44;
      }
    }
  }
  const {data:scaled,info}=await sharp(bytes,{raw:{width:w,height:h*flight,channels:3}})
    .resize({width:w*zoom,kernel:'nearest'}).raw().toBuffer({resolveWithObject:true});
  await sharp(scaled,{raw:info}).extract({left:0,top:0,width:w*zoom,height:h*zoom})
    .png().toFile(path.join(__dirname,'beasts-catalog.png'));
  const gif=await sharp(scaled,{raw:{...info,pageHeight:h*zoom}})
    .gif({delay:Array(flight).fill(delay),loop:0,colours:256,dither:0,keepDuplicateFrames:true}).toBuffer();
  assert.equal((await sharp(gif,{animated:true}).metadata()).pages,flight);
  fs.writeFileSync(path.join(__dirname,'beasts-companions.gif'),gif);
}

// Each column of the atlas follows one family. Light diamonds indicate the stage.
async function evolutionSheet(data) {
  const w=328, h=328, rgb=Buffer.alloc(w*h*3,Buffer.from([16,15,38]));
  function dot(x,y,c) {
    const at=(y*w+x)*3;
    rgb[at]=(c>>16)&255; rgb[at+1]=(c>>8)&255; rgb[at+2]=c&255;
  }
  for(let i=0;i<12;i++) {
    const left=(i%2)*164, top=Math.floor(i/2)*54;
    for(let j=0;j<3;j++) {
      const x0=left+1+j*54, y0=top+2;
      const accent=[0x70cbdc,0xd2a8ff,0xffca60][j];
      for(let y=0;y<54;y++)for(let x=0;x<54;x++){
        const dx=x-26,dy=y-24;
        let color=0x100f26;
        if(x>0 && x<53 && y>0 && y<53 && Math.abs(dx)+Math.abs(y-26)<49) {
          const l=Math.round(23*Math.max(0,1-(dx*dx+dy*dy)/610));
          color=[0x172042,0x251c49,0x321e3b][j]+l*0x010102;
          if(y===1 && x>20 && x<32) color=accent;
        }
        if(x>=6&&x<46&&y>=4&&y<44) {
          const src=(((i*3+j)*40+y-4)*40+x-6)*4;
          if(data[src+3]) color=data.readUIntBE(src,3);
        }
        dot(x0+x,y0+y,color);
      }
      for(let p=0;p<=j;p++)for(let dx=-2;dx<=2;dx++)for(let dy=-2;dy<=2;dy++){
        if(Math.abs(dx)+Math.abs(dy)<=2)dot(x0+26+p*8-j*4+dx,y0+48+dy,dy<0?0xfff7e0:accent);
      }
    }
  }
  await sharp(rgb,{raw:{width:w,height:h,channels:3}})
    .resize({width:w*4,kernel:'nearest'}).png().toFile(path.join(__dirname,'evolution-catalog.png'));
}

async function main() {
  const output = render();
  const frames = output.subarray(0, count * frameBytes);
  if (evolution) await evolutionSheet(output.subarray(frames.length));
  else if (beasts) await guardians(output.subarray(frames.length));
  if (skins) {
    const tiles = [];
    let start = frames.length;
    for(let i=0;i<(fairies ? 8:9);i++){
      for(let k=0;k<(fairies ? 2:5);k++){
        const width=k ? 40:80, height=k ? 40:64;
        const end=start+width*height*4;
        tiles.push({input:output.subarray(start,end),raw:{width,height,channels:4},
          left:fairies ? 132*(i%4)+(k?85:2) : 176*(i%3)+(k?84+(k-1)%2*42:2),
          top:fairies ? 84*Math.floor(i/4)+(k?21:8) : 90*Math.floor(i/3)+(k?3+42*Math.floor((k-1)/2):11)});
        start=end;
      }
    }
    const grid = await sharp({create:{width:528,height:fairies ? 168:270,channels:4,background:'#211d39'}})
      .composite(tiles).png().toBuffer();
    await sharp(grid).resize({width:2112,kernel:'nearest'}).png().toFile(path.join(__dirname,name+'-catalog.png'));
    if (fairies) await fittingRoom(output.subarray(start));
  }
  if (squad) {
    for (const [i, pose] of [[5, 'ready'], [beasts ? 80 : 55, 'formation']]) {
      await sharp(frames.subarray(i * frameBytes, (i + 1) * frameBytes),
        { raw: { width, height, channels: 4 } }).resize({width: 1920, kernel: 'nearest'})
        .png().toFile(path.join(__dirname, name + '-' + pose + '.png'));
    }
  }
  const sheet = await contactSheet(frames);
  // One palette for the entire sequence prevents color shimmer on static art.
  // Leave room for the GIF encoder's transparent unchanged pixels.
  const indexed = await sharp(frames, { raw }).png({ palette: true, colours: 255,
    dither: 0, effort: 7, compressionLevel: 1 }).toBuffer();
  const { data: pixels, info } = await sharp(indexed).ensureAlpha()
    .resize({ width: width * scale, kernel: 'nearest' }).raw().toBuffer({ resolveWithObject: true });
  const gif = await sharp(pixels, { raw: { ...info, pageHeight: height * scale } })
    .gif({ delay: Array(count).fill(delay), loop: 0, colours: 256, dither: 0, effort: 5, keepDuplicateFrames: true })
    .toBuffer();

  const meta = await sharp(gif, { animated: true }).metadata();
  assert.equal(meta.width, width * scale);
  assert.equal(meta.pageHeight, height * scale);
  assert.equal(meta.pages, count);
  assert.deepEqual(meta.delay, Array(count).fill(delay));
  assert.equal(meta.loop, 0);
  fs.writeFileSync(gifName, gif);
  fs.writeFileSync(sheetName, sheet);
  console.log(`${gifName}  ${meta.width}x${meta.pageHeight}  ${count} frames, ${1000 / delay} fps, ${count * delay / 1000} s, ${Math.round(gif.length / 1024)} KiB`);
  console.log(sheetName);
}

main().catch(error => { console.error(error); process.exitCode = 1; });
