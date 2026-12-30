#!/bin/bash
# package.sh <folder> [linux] [windows]: folders and archives that are ready to run. The system image comes from the release of Tinydroid that this version is based on; whoever has built one
# (tools/dev/setup.sh) names it in SYS. PROFILE=quick builds faster. Windows needs cargo-zigbuild and Zig (tools/dev/zig.txt).
set -e
cd "$(dirname "$0")/.."; mkdir -p "$1"; O=$(realpath "$1"); shift; [ $# != 0 ] || set -- linux; P=${PROFILE:-release}; C=target/tinydroid-0.11.5; U=https://github.com/zhinea/tinydroid/releases/download/v0.11.5; mkdir -p $C
get() { [ -f $C/$1 ] || { curl -fL --retry 3 -o $C/$1.part $U/$1; mv $C/$1.part $C/$1; }; echo "$2  $C/$1" | sha256sum -c --quiet || { echo "$C/$1 is not the file it should be"; exit 1; }; }
if [ -z "$SYS" ]; then
  get tinydroid-v0.11.5-linux-x86_64.tar.xz ea4dda0ab312f455ba64d6c276074c3736fa8a7643086c8d2b88c5ec30207730
  [ -d $C/image/system ] || { rm -rf $C/t; mkdir $C/t; tar -xJf $C/tinydroid-v0.11.5-linux-x86_64.tar.xz -C $C/t --strip-components=1 tinydroid-linux-x86_64/image; mv $C/t/image $C/image; rm -rf $C/t; }
  SYS=$C/image
fi
# our Java part goes into the image. That takes javac and two files of the Android SDK: ANDROID_HOME, or TOOLS as tools/dev/setup.sh fills it
last() { ls -1d "$@" 2>/dev/null | sort -V | tail -n 1; }
T=${TOOLS:-$HOME/tinydroid-tools}; D8=$(last $T/android-15/lib/d8.jar ${ANDROID_HOME:-/none}/build-tools/*/lib/d8.jar || true); JAR=$(last $T/android-11/android.jar ${ANDROID_HOME:-/none}/platforms/android-[0-9]*/android.jar || true)
if command -v javac > /dev/null && [ -n "$D8" ] && [ -n "$JAR" ]; then
  N=$C/image-ours; rm -rf $N; cp -a --reflink=auto "$SYS" $N; rm -f $N/system/framework/*.idx
  python3 tools/dev/dexstub.py $C/fwstubs.jar $(ls -1 $N/system/framework/*.dex | grep -v '/tinydroid\.dex$')
  BT=$(dirname $(dirname "$D8")) STUBS=$C/fwstubs.jar LIB=$JAR bash java/build.sh $PWD/$C/tinydroid.dex; python3 tools/arrange.py $C/tinydroid.dex
  cp --remove-destination $C/tinydroid.dex $N/system/framework/
  cargo build --profile $P -p tinydroid --no-default-features; python3 -I tools/dev/first.py target/$P/tinydroid $N; SYS=$N
else echo "no javac or no Android SDK: this package has the Java part of Tinydroid 0.11.5, without what Manydroid has changed there"; [ -z "$STRICT" ] || exit 1; fi
# the licence of the OpenJDK classes wants their source code beside every package
get openjdk-classes-src.tar.gz c6f23102f8e894be9ecfd0fc13a8c9d0f859d808f8082d8f8955cdfde3dc98cd; cp $C/openjdk-classes-src.tar.gz $O/
for s; do
  D=$O/manydroid-$s-x86_64; rm -rf $D; mkdir $D
  case $s in
    linux) cargo build --profile $P -p tinydroid -p manydroid --no-default-features; cp target/$P/{manydroid,tinydroid} $D/; cp -a $SYS $D/image; cp LICENSE NOTICE README.md $D/; tar -C $O --owner=0 --group=0 --numeric-owner -cf - manydroid-linux-x86_64 | xz -T0 > $D.tar.xz;;
    windows)
      cargo zigbuild --profile $P -p tinydroid -p manydroid --no-default-features --target x86_64-pc-windows-gnu; cp target/x86_64-pc-windows-gnu/$P/{manydroid,tinydroid}.exe $D/; mkdir $D/image
      # Windows gives symbolic links only to administrators: a list of them instead
      (cd $SYS && find . -type l -printf '/%P\t%l\n') > $D/image/links.txt; (cd $SYS && find . -type f -print0 | tar -cf - --null -T -) | tar -C $D/image -xf -
      cp LICENSE $D/LICENSE.txt; cp NOTICE $D/NOTICE.txt; cp README.md $D/; rm -f $D.zip; (cd $O && zip -q -9 -r $D.zip manydroid-windows-x86_64);;
    *) echo "linux or windows, not $s"; exit 2;;
  esac
done
ls -la $O
