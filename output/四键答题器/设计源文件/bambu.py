#!/usr/bin/env python3
"""用 macOS 本机 Bambu Studio 的 P2S 预设组盘，并在临时目录重新打开、切片核验。
python3 bambu.py output.3mf a.stl b.stl [...]
只输出可编辑工程，不调用打印或上传。依赖 Python 3.9+ 和本机 Bambu Studio。
"""
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import xml.etree.ElementTree as ET
from zipfile import ZipFile

APP = Path('/Applications/BambuStudio.app/Contents')
BIN = APP / 'MacOS/BambuStudio'
BBL = APP / 'Resources/profiles/BBL'
PRESETS = {'machine': 'Bambu Lab P2S 0.4 nozzle', 'process': '0.12mm High Quality @BBL P2S',
           'filament': 'Bambu PLA Basic @BBL P2S'}
SETTINGS = dict(layer_height='0.1', initial_layer_print_height='0.2', wall_loops='3',
                brim_type='no_brim', enable_support='0', curr_bed_type='Textured PEI Plate')

def load(kind, name):
    d = json.loads((BBL / kind / (name + '.json')).read_text(encoding='utf8'))
    base = load(kind, d.pop('inherits')) if 'inherits' in d else {}
    for template in d.pop('include', []):
        base.update(load(kind, template))
    return {**base, **d}

def check(condition, label):
    if not condition:
        raise RuntimeError(label)

def build(out, models, tmp):
    def run(*args):
        p = subprocess.run([BIN, *args], cwd=tmp, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, text=True, errors='replace')
        if p.stdout.strip():
            print(p.stdout.strip(), file=sys.stderr)
        check(p.returncode == 0, f'Bambu Studio exit {p.returncode}')
    for kind, name in PRESETS.items():
        settings = load(kind, name)
        if kind == 'filament':
            settings['filament_colour'] = [{'00':'#566776','01':'#DA4539','02':'#1876CE'}.get(out.stem[:2],'#566776')]
        if kind == 'process':
            settings.update(SETTINGS, different_settings_to_system=['brim_type;layer_height;wall_loops','',''])
        (tmp / (kind + '.json')).write_text(json.dumps(settings), encoding='utf8')
    project = tmp / 'editable.3mf'
    run('--load-settings', f'{tmp}/machine.json;{tmp}/process.json',
        '--load-filaments', tmp/'filament.json', '--orient', '0', '--arrange', '1',
        '--ensure-on-bed', '--export-3mf', project, *models)
    with ZipFile(project) as z:
        check(not any(n.endswith('.gcode') for n in z.namelist()), 'expected an editable project')
        conf = json.loads(z.read('Metadata/project_settings.config'))
        check(all(conf.get(k) == v for k,v in SETTINGS.items()), 'unexpected process settings')
        check(conf['printer_settings_id'] == PRESETS['machine'] and
              conf['filament_settings_id'] == [PRESETS['filament']], 'unexpected machine or filament')
        model = ET.fromstring(z.read('Metadata/model_settings.config'))
        check(len(model.findall('object')) == len(models) and len(model.findall('plate')) == 1,
              'unexpected model or plate count')
        for stat in model.iter('mesh_stat'):
            if any(int(v) for k,v in stat.attrib.items() if k != 'face_count'):
                print('Mesh repair', stat.attrib, file=sys.stderr)
    sliced = tmp / 'verify.3mf'
    run('--orient', '0', '--arrange', '0', '--slice', '0', '--export-3mf', sliced, project)
    result = json.loads((tmp/'result.json').read_text(encoding='utf8'))
    plate, = result['sliced_plates']
    check(not result['return_code'] and abs(result['layer_height'] - .1) < 1e-5
          and result['wall_loops'] == 3, 'unexpected slice settings or status')
    objects = plate['objects']
    check(len(objects) == len(models) and all(abs(o['bbox']['z']) < 1e-3 for o in objects),
          'not all objects are on the bed')
    with ZipFile(sliced) as z:
        info = ET.fromstring(z.read('Metadata/slice_info.config')).find('plate')
        props = {p.get('key'):p.get('value') for p in info.findall('metadata')}
        check(props['outside'] == 'false' and props['support_used'] == 'false' and
              sum(o.get('skipped') == 'false' for o in info.findall('object')) == len(models),
              'a part was skipped, out of bounds, or used supports')
        header = z.open('Metadata/plate_1.gcode').read(1024).decode(errors='replace')
    print(out.name, f'• {len(models)} objects • 1 plate • {props["weight"]} g • {props["prediction"]} s')
    for line in header.splitlines():
        if line.startswith(('; model printing time:', '; total layer number:', '; object max height:')):
            print(line[2:])
    print('Plate warnings:', plate.get('warning_message') or 'none')
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(project.read_bytes())

if __name__ == '__main__':
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    dest, *src = [Path(s).resolve() for s in sys.argv[1:]]
    check(dest.suffix.lower() == '.3mf' and all(f.suffix.lower() == '.stl' and f.is_file() for f in src),
          'expected output.3mf and one or more .stl files')
    with TemporaryDirectory(prefix='bambu-check-') as work:
        build(dest, src, Path(work))
