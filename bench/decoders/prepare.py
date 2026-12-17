"""Extract equal 16-byte windows from real ELF function starts outside the repository."""
from elftools.elf.elffile import ELFFile
from pathlib import Path
import io
import sys
import zipfile

root = Path(sys.argv[1])
for mode, abi in [('a64','arm64-v8a'), ('arm','armeabi-v7a'), ('thumb','armeabi-v7a'), ('x86','x86'), ('x64','x86_64')]:
    windows = {}
    for apk in ['godot', 'rn', 'unity']:
        with zipfile.ZipFile(root / (apk+'.apk')) as z:
            for p in sorted(z.namelist()):
                if not p.startswith('lib/'+abi+'/') or not p.endswith('.so'):
                    continue
                data = z.read(p)
                elf = ELFFile(io.BytesIO(data))
                text = elf.get_section_by_name('.text')
                if not text:
                    continue
                for tab in ('.dynsym','.symtab'):
                    syms = elf.get_section_by_name(tab)
                    if not syms:
                        continue
                    for sym in syms.iter_symbols():
                        addr = sym['st_value']
                        if sym['st_info']['type'] != 'STT_FUNC':
                            continue
                        if abi == 'armeabi-v7a':
                            if bool(addr & 1) != (mode == 'thumb'):
                                continue
                            addr &= ~1
                        pos = addr - text['sh_addr']
                        if 0 <= pos <= text['sh_size']-16:
                            start = text['sh_offset']+pos
                            windows[(apk,p,addr)] = data[start:start+16]
                        if len(windows)>=1000:
                            break
                    if len(windows)>=1000:
                        break
                if len(windows)>=1000:
                    break
        if len(windows)>=1000:
            break
    (root / (mode+'.bin')).write_bytes(b''.join(windows.values()))
    print(mode,len(windows))
