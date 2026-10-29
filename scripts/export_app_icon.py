"""Export the user-owned master; Android uses the explicitly approved foreground scale.
Run with a Python environment containing Pillow. Android evidence is static only.
"""
from pathlib import Path
import hashlib,json
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
SOURCE=ROOT/"assets/brand/app-icon-original.png"
EXPECTED="ad3d855805b5128207276e03b27ebc4f2757fbfab30f229d7cf2eb70d556f37f"
assert hashlib.sha256(SOURCE.read_bytes()).hexdigest()==EXPECTED
master=Image.open(SOURCE).convert("RGBA")
assert master.size==(1254,1254) and master.getchannel("A").getextrema()==(255,255)
resample=Image.Resampling.LANCZOS
icons=ROOT/"apps/desktop-mobile/src-tauri/icons"
sizes={"32x32.png":32,"128x128.png":128,"128x128@2x.png":256,"icon.png":512,"StoreLogo.png":50}
for n in [30,44,71,89,107,142,150,284,310]:sizes[f"Square{n}x{n}Logo.png"]=n
for name,size in sizes.items():master.resize((size,size),resample).save(icons/name)
master.save(icons/"icon.ico",format="ICO",sizes=[(n,n) for n in [16,20,24,32,40,48,64,96,128,256]])
master.save(icons/"icon.icns",format="ICNS")
# Flattened RGB does not contain the hidden background behind the owl.
# Preserve an exact pixel partition: foreground retains the original central region,
# including ample original orange margin. Hidden background extends each source row's
# own edge color; it is not a claim that the unknown underlying texture was recovered.
# At rest the recomposite is byte-identical to the whole original. No artwork pixels
# move relative to its original canvas. Launcher motion/masks require device QA.
foreground=Image.new("RGBA",master.size,(0,0,0,0));background=master.copy()
box=(188,188,1066,1066)
foreground.paste(master.crop(box),box[:2])
for y in range(box[1],box[3]):
    edge=master.getpixel((box[0]-1,y))
    for x in range(box[0],box[2]):background.putpixel((x,y),edge)
assert Image.alpha_composite(background,foreground).tobytes()==master.tobytes()
def adaptive_layer(side,is_background):
    # Android's 108dp canvas has a 72dp nominal viewport: compensate packaging only.
    inner=round(side*2/3);pad=(side-inner)//2
    original=master.resize((inner,inner),resample)
    scaled=tuple(round(v*inner/master.width) for v in box)
    resized=original.copy() if is_background else Image.new("RGBA",original.size,(0,0,0,0))
    if is_background:
        for y in range(scaled[1],scaled[3]):
            edge=original.getpixel((scaled[0]-1,y))
            for x in range(scaled[0],scaled[2]):resized.putpixel((x,y),edge)
    else:resized.paste(original.crop(scaled),scaled[:2])
    out=Image.new("RGBA",(side,side),(0,0,0,0));out.paste(resized,(pad,pad))
    if is_background:
        # Extend existing edge pixels into the OS motion area, no added plate.
        for y in range(side):
            for x in range(side):
                if x<pad or x>=pad+inner or y<pad or y>=pad+inner:
                    out.putpixel((x,y),resized.getpixel((min(inner-1,max(0,x-pad)),min(inner-1,max(0,y-pad)))))
    return out
res=ROOT/"apps/desktop-mobile/src-tauri/gen/android/app/src/main/res"
for density,legacy,adaptive in [("mdpi",48,108),("hdpi",72,162),("xhdpi",96,216),("xxhdpi",144,324),("xxxhdpi",192,432)]:
    folder=res/f"mipmap-{density}";folder.mkdir(exist_ok=True)
    for name in ["ic_launcher.png","ic_launcher_round.png"]:master.resize((legacy,legacy),resample).save(folder/name)
    adaptive_layer(adaptive,False).save(folder/"ic_launcher_foreground.png")
(res/"drawable-nodpi").mkdir(exist_ok=True)
adaptive_layer(432,False).save(res/"drawable-nodpi/nanfeng_icon_foreground.png")
adaptive_layer(432,True).save(res/"drawable-nodpi/nanfeng_icon_background.png")
for name,resource in [("drawable/ic_launcher_background.xml","nanfeng_icon_background"),("drawable-v24/ic_launcher_foreground.xml","nanfeng_icon_foreground"),("drawable/ic_launcher_foreground.xml","nanfeng_icon_foreground")]:
    (res/name).write_text(f'<?xml version="1.0" encoding="utf-8"?>\n<bitmap xmlns:android="http://schemas.android.com/apk/res/android" android:src="@drawable/{resource}" android:gravity="fill" android:filter="true" />\n',encoding="utf-8")
# Explicit user-approved Android foreground enlargement; original master and background remain unchanged.
for name in ["drawable/ic_launcher_foreground.xml","drawable-v24/ic_launcher_foreground.xml"]:
    (res/name).write_text('<?xml version="1.0" encoding="utf-8"?>\n<!-- User approved 2026-10-22: enlarge current Android foreground another 20% (1.25 * 1.20 = 1.50); keep source/background bytes. -->\n<inset xmlns:android="http://schemas.android.com/apk/res/android"\n    android:insetLeft="-25%" android:insetRight="-25%"\n    android:insetTop="-25%" android:insetBottom="-25%">\n    <bitmap android:src="@drawable/nanfeng_icon_foreground" android:gravity="fill" android:filter="true" />\n</inset>\n',encoding="utf-8")
(res/"mipmap-anydpi-v26").mkdir(exist_ok=True)
for name in ["ic_launcher.xml","ic_launcher_round.xml"]:
    (res/"mipmap-anydpi-v26"/name).write_text('<?xml version="1.0" encoding="utf-8"?>\n<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n    <background android:drawable="@drawable/ic_launcher_background" />\n    <foreground android:drawable="@drawable/ic_launcher_foreground" />\n</adaptive-icon>\n',encoding="utf-8")
manifest=res.parent/"AndroidManifest.xml";text=manifest.read_text(encoding="utf-8")
if "android:roundIcon=" not in text:text=text.replace('android:icon="@mipmap/ic_launcher"','android:icon="@mipmap/ic_launcher"\n        android:roundIcon="@mipmap/ic_launcher_round"')
manifest.write_text(text,encoding="utf-8")
print(json.dumps({"source_sha256":EXPECTED,"source_size":list(master.size),"windows_png":len(sizes),"ico_entries":len(Image.open(icons/"icon.ico").ico.sizes()),"android_master_composite_exact":True,"android_actual_launcher_verified":False}))
