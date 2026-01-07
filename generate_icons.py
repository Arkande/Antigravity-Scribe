import struct
import zlib
import os

def create_png(width, height, color_rgba):
    # PNG signature
    png = b'\x89PNG\r\n\x1a\n'

    # IHDR
    ihdr_content = struct.pack('!IIBBBBB', width, height, 8, 6, 0, 0, 0)
    ihdr = struct.pack('!I', len(ihdr_content)) + b'IHDR' + ihdr_content + struct.pack('!I', zlib.crc32(b'IHDR' + ihdr_content))
    png += ihdr

    # IDAT
    raw_data = b''
    for _ in range(height):
        # Filter type 0 (None)
        raw_data += b'\x00'
        raw_data += struct.pack('BBBB', *color_rgba) * width
    
    compressed = zlib.compress(raw_data)
    idat = struct.pack('!I', len(compressed)) + b'IDAT' + compressed + struct.pack('!I', zlib.crc32(b'IDAT' + compressed))
    png += idat

    # IEND
    iend_content = b''
    iend = struct.pack('!I', len(iend_content)) + b'IEND' + iend_content + struct.pack('!I', zlib.crc32(b'IEND' + iend_content))
    png += iend

    return png

# Blue icon: R=0, G=100, B=200, A=255
icon_data = create_png(128, 128, (0, 100, 200, 255))
icon_small_data = create_png(32, 32, (0, 100, 200, 255))

base_dir = "src-tauri/icons"
if not os.path.exists(base_dir):
    os.makedirs(base_dir)

with open(f"{base_dir}/icon.png", "wb") as f:
    f.write(icon_data)
with open(f"{base_dir}/128x128.png", "wb") as f:
    f.write(icon_data)
with open(f"{base_dir}/32x32.png", "wb") as f:
    f.write(icon_small_data)

print("Icons generated successfully.")
