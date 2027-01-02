from bambu import build, TemporaryDirectory, Path
root = Path(__file__).resolve().parents[1]
for name, parts in [('00_先试装_试孔板与接收器','01 02 03'),('01_红队_单纹答题器','11 12 13 21 22'),('02_蓝队_双纹答题器','11 12 14 21 22')]:
    with TemporaryDirectory(prefix='bambu-check-') as tmp:
        build(root/'BambuStudio'/(name+'.3mf'),[next((root/'STL').glob(i+'_*.stl')) for i in parts.split()],Path(tmp))
