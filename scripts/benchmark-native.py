"""Measure fresh CLI workers. Python 3.11+, no extra packages. RSS needs wait4."""
from pathlib import Path
from statistics import median
import subprocess
import json
import os
import sys
import tempfile
import time

cases = [
    ('godot','arm64-v8a/libc++_shared.so','auto'),
    ('godot','armeabi-v7a/libc++_shared.so','arm'),
    ('unity','armeabi-v7a/libunity.so','thumb'),
    ('godot','x86/libc++_shared.so','auto'),
    ('godot','x86_64/libc++_shared.so','auto'),
    ('qt','arm64-v8a/libqfield_arm64-v8a.so','auto'),
    ('godot','arm64-v8a/libgodot_android.so','auto'),
    ('flutter','arm64-v8a/libapp.so','auto'),
    ('brush','arm64-v8a/libil2cpp.so','auto')
]


def run(args):
    with tempfile.TemporaryFile() as f:
        start = time.perf_counter()
        with subprocess.Popen(args, stdout=f) as proc:
            if hasattr(os,"wait4"):
                _,status,usage=os.wait4(proc.pid,0)
                proc.returncode=os.waitstatus_to_exitcode(status)
                rss=usage.ru_maxrss/(1048576 if sys.platform=="darwin" else 1024)
            else:
                proc.wait()
                rss=None
            if proc.returncode:
                raise RuntimeError(args)
        duration=(time.perf_counter()-start)*1000
        f.seek(0)
        item=json.loads(f.read() or b'{}')
        return dict(item,peak=rss,wall_ms=duration)


def main(folder,worker,fixture=None):
    if fixture:
        cases.append(('fixture','riscv64/libfixture.so','auto'))
    for name,p,mode in cases:
        args=[worker,fixture if name=='fixture' else folder/(name+'.apk'),'lib/'+p,mode]
        baseline=run(args+['load-only'])
        results=[run(args) for _ in range(3)]
        item={k:round(median(r[k] for r in results),4) if type(v)==float else v
              for k,v in results[0].items()}
        if baseline["peak"] is not None:
            item["baseline"]=round(baseline["peak"],2)
            item["peak"]=round(max(r["peak"] for r in results),2)
        print(json.dumps(dict(item,sample=name,path=p)),flush=True)


if __name__=="__main__":
    main(Path(sys.argv[1]),Path(sys.argv[2]).resolve(),*sys.argv[3:])
