"""Generate PPim desktop icons from the supplied logo using macOS sips.

Only padding, resizing and format conversion are performed; the supplied
artwork remains unchanged. Run on macOS: python3 packaging/generate-icons.py
"""
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile

root = Path(__file__).resolve().parent
source = root / 'brand' / 'ppimlogo.jpeg'
icons = root / 'icons'

def sips(*args):
    subprocess.run(['sips', *map(str, args)], check=True, stdout=subprocess.DEVNULL)

with tempfile.TemporaryDirectory(prefix='ppim-icons-') as temp:
    tmp = Path(temp)
    square = tmp / 'source.png'
    sips('-s', 'format', 'png', source, '--out', square)
    sips('--padToHeightWidth', '1078', '1078', '--padColor', 'FFFFFF', square)
    sizes = [16, 24, 32, 48, 64, 128, 180, 256, 512, 1024]
    for size in sizes:
        sips('-z', size, size, square, '--out', tmp / f'{size}.png')
    for size in [48, 180, 256, 1024]:
        shutil.copyfile(tmp / f'{size}.png', icons / ('ppim.png' if size == 1024 else f'ppim-{size}.png'))
    # Modern ICNS entries contain PNG payloads. Include standard and Retina sizes.
    chunks = []
    for kind, size in [('icp4', 16), ('icp5', 32), ('icp6', 64), ('ic07', 128),
                       ('ic08', 256), ('ic09', 512), ('ic10', 1024), ('ic11', 32),
                       ('ic12', 64), ('ic13', 256), ('ic14', 512)]:
        data = (tmp / f'{size}.png').read_bytes()
        chunks.append(kind.encode('ascii') + struct.pack('>I', len(data) + 8) + data)
    content = b''.join(chunks)
    (root / 'macos' / 'AppIcon.icns').write_bytes(b'icns' + struct.pack('>I', len(content) + 8) + content)
    windows_sizes = [16, 24, 32, 48, 64, 128, 256]
    payloads = [(size, (tmp / f'{size}.png').read_bytes()) for size in windows_sizes]
    offset = 6 + 16 * len(payloads)
    entries = []
    for size, data in payloads:
        entries.append(struct.pack('<BBBBHHII', size % 256, size % 256, 0, 0, 1, 32, len(data), offset))
        offset += len(data)
    (icons / 'AppIcon.ico').write_bytes(struct.pack('<HHH', 0, 1, len(payloads)) + b''.join(entries) + b''.join(data for _, data in payloads))
print('Generated PNG, macOS ICNS and Windows ICO resources from ppimlogo.jpeg.')
