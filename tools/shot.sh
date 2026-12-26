#!/bin/sh
# shot.sh /abs/page.html out.png [light|dark] [height]: 390px-wide screenshot in a private headless Chrome
P=$(mktemp -d); H=${4:-5000}; S=1; [ "$3" = dark ] && S=0; rm -f "$2"
echo "<body style='margin:0;background:#888'><iframe src='file://$1' style='border:0;width:390px;height:${H}px'></iframe>" > "$P/w.html"
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --user-data-dir="$P/c" --no-first-run --hide-scrollbars --allow-file-access-from-files --window-size=500,$H --blink-settings=preferredColorScheme=$S --screenshot="$P/o.png" "file://$P/w.html" >/dev/null 2>&1 &
C=$!; i=0; while [ ! -s "$P/o.png" ] && [ $i -lt 40 ]; do sleep .5; i=$((i+1)); done; sleep 1; kill $C 2>/dev/null
python3 -c "import sys;from PIL import Image;Image.open(sys.argv[1]).crop((0,0,390,int(sys.argv[3]))).save(sys.argv[2])" "$P/o.png" "$2" "$H"; rm -rf "$P"; ls -la "$2"
