#!/usr/bin/env python3
"""壁紙アプリの負荷を測り、1 回の計測を 1 行の JSON にして書き足す。標準ライブラリーだけで動く。

使い方: measure.py --root <作業ディレクトリ> --out <結果.jsonl> [--rounds 5] [--seconds 60] [--only 名前,...] [--keep-waybar]

作業ディレクトリに置くもの:
  moonshade/moonshade  neowall/bin/neowall  scenes/*.lua,*.glsl  videos/*.mp4  still.png
swaybg と mpvpaper は PATH から使う。niri の上で動かす。
#195 で足したアプリ（あれば測る）:
  launch/ の *.sh  bin/（papertoy・wallpaperd・wallpaperd-wamrc）  webp/*.webp  owp/*/scene.wasm  lwe/*/
"""

import argparse
import glob
import json
import os
import random
import signal
import subprocess
import sys
import time

BATTERY = "/sys/class/power_supply/BAT0"
GPU = "/sys/class/drm/card0/device"
OUTPUT = "eDP-1"
MPV_OPTIONS = "no-audio loop hwdec=vaapi"
# バッテリーの電力の値は遅れて追従し、条件を変えてから落ち着くまで約 60 秒かかる。
SETTLE = 60
TICK = os.sysconf("SC_CLK_TCK")


def read(path):
    with open(path) as f:
        return f.read().strip()


def conditions(root):
    """(名前, コマンド) の並び。コマンドが None なら壁紙なし。"""
    moonshade = [f"{root}/moonshade/moonshade", "-f", "60", "-o", OUTPUT]
    result = [("none", None), ("swaybg", ["swaybg", "-o", OUTPUT, "-m", "fill", "-i", f"{root}/still.png"])]
    for scene in ("geometry", "glow", "tree", "aurora"):
        lua, glsl = f"{root}/scenes/{scene}.lua", f"{root}/scenes/{scene}.glsl"
        if os.path.exists(lua):
            result.append((f"{scene}/moonshade-lua", moonshade + [lua]))
        if os.path.exists(glsl):
            result.append((f"{scene}/moonshade-glsl", moonshade + [glsl]))
            config = f"{root}/neowall-{scene}.vibe"
            with open(config, "w") as f:
                f.write(f"default {{\n  shader {glsl}\n  shader_fps 60\n}}\n")
            result.append((f"{scene}/neowall", [f"{root}/neowall/bin/neowall", "-f", "-c", config]))
        for codec in ("h264", "av1"):
            video = f"{root}/videos/{scene}.{codec}.mp4"
            result.append((f"{scene}/mpvpaper-{codec}", ["mpvpaper", "-o", MPV_OPTIONS, OUTPUT, video]))
        # #195 で足したアプリ。作業ディレクトリに置いたものだけ測る。
        h264, webp, wasm = f"{root}/videos/{scene}.h264.mp4", f"{root}/webp/{scene}.webp", f"{root}/owp/{scene}/scene.wasm"
        lwe = f"{root}/lwe/{scene}"
        extra = [
            ("gslapper", [f"{root}/gslapper.sh", OUTPUT, h264], h264),
            ("awww", [f"{root}/awww.sh", OUTPUT, webp], webp),
            ("papertoy", [f"{root}/bin/papertoy", "--output", "0", glsl], glsl),
            ("openwallpaper", [f"{root}/openwallpaper.sh", OUTPUT, wasm], wasm),
            ("linux-wallpaperengine", [f"{root}/lwe.sh", OUTPUT, lwe], lwe),
        ]
        result += [(f"{scene}/{app}", cmd) for app, cmd, scene_file in extra if os.path.exists(cmd[0]) and os.path.exists(scene_file)]
    return result


def tree(pid):
    """pid とその子孫。"""
    pids = [pid]
    for p in pids:
        for path in glob.glob(f"/proc/{p}/task/*/children"):
            pids += [int(c) for c in read(path).split()]
    return pids


def cpu_seconds(pids):
    total = 0
    for p in pids:
        fields = read(f"/proc/{p}/stat").rsplit(")", 1)[1].split()
        total += int(fields[11]) + int(fields[12])
    return total / TICK


def system_busy_seconds():
    v = [int(x) for x in read("/proc/stat").split("\n")[0].split()[1:9]]
    return (sum(v) - v[3] - v[4]) / TICK


def drm(pids):
    """fdinfo の GPU の使用時間（ns）とメモリー（KiB）。同じ client-id は 1 回だけ数える。"""
    clients = {}
    for p in pids:
        for path in glob.glob(f"/proc/{p}/fdinfo/*"):
            try:
                info = dict(line.split(":", 1) for line in read(path).split("\n") if line.startswith("drm-"))
            except OSError:
                continue
            if "drm-client-id" in info:
                clients[info["drm-client-id"].strip()] = info
    total = {}
    for info in clients.values():
        for key, value in info.items():
            if key.startswith("drm-engine-") or key in ("drm-memory-vram", "drm-memory-gtt"):
                total[key[4:].strip()] = total.get(key[4:].strip(), 0) + int(value.split()[0])
    return total


def pss_kib(pids):
    return sum(
        int(line.split()[1])
        for p in pids
        for line in read(f"/proc/{p}/smaps_rollup").split("\n")
        if line.startswith("Pss:")
    )


def hwmon(name):
    return next(h for h in glob.glob("/sys/class/hwmon/hwmon*") if read(f"{h}/name") == name)


def mean(values):
    return sum(values) / len(values)


def measure(name, command, seconds, log):
    niri = int(subprocess.check_output(["pgrep", "-xo", "niri"]))
    gpu_hwmon = hwmon("amdgpu")
    process = None
    if command:
        process = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
    try:
        time.sleep(SETTLE)
        if process and process.poll() is not None:
            raise RuntimeError(f"{name}: exited with {process.returncode}")
        pids = tree(process.pid) if process else []
        t0 = time.monotonic()
        before = (cpu_seconds(pids), cpu_seconds([niri]), system_busy_seconds(), drm(pids), drm([niri]))
        energy = int(read(f"{BATTERY}/energy_now"))
        samples = {"battery_w": [], "soc_w": [], "gpu_busy": [], "vcn_busy": []}
        for i in range(1, seconds + 1):
            time.sleep(max(0, t0 + i - time.monotonic()))
            samples["battery_w"].append(int(read(f"{BATTERY}/power_now")) / 1e6)
            samples["soc_w"].append(int(read(f"{gpu_hwmon}/power1_input")) / 1e6)
            samples["gpu_busy"].append(int(read(f"{GPU}/gpu_busy_percent")))
            samples["vcn_busy"].append(int(read(f"{GPU}/vcn_busy_percent")))
        after = (cpu_seconds(pids), cpu_seconds([niri]), system_busy_seconds(), drm(pids), drm([niri]))
        elapsed = time.monotonic() - t0
        percent = lambda i: (after[i] - before[i]) / elapsed * 100
        engines = lambda i: {
            k[7:]: (after[i][k] - before[i].get(k, 0)) / 1e9 / elapsed * 100
            for k in after[i]
            if k.startswith("engine-") and after[i][k] > before[i].get(k, 0)
        }
        return {
            "name": name,
            "status": read(f"{BATTERY}/status"),
            "capacity": int(read(f"{BATTERY}/capacity")),
            "energy_w": (energy - int(read(f"{BATTERY}/energy_now"))) / 1e6 / (elapsed / 3600),
            **{k: mean(v) for k, v in samples.items()},
            "battery_w_samples": samples["battery_w"],
            "cpu_app": percent(0),
            "cpu_niri": percent(1),
            "cpu_system": percent(2),
            "engines_app": engines(3),
            "engines_niri": engines(4),
            "pss_mib": pss_kib(pids) / 1024,
            "vram_mib": after[3].get("memory-vram", 0) / 1024,
            "gtt_mib": after[3].get("memory-gtt", 0) / 1024,
            "brightness": int(read(glob.glob("/sys/class/backlight/*/brightness")[0])),
            "seconds": elapsed,
            "time": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        }
    finally:
        if process and process.poll() is None:
            os.killpg(process.pid, signal.SIGTERM)
            try:
                process.wait(5)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait()


def set_charge(mode):
    with open(f"{BATTERY}/charge_behaviour", "w") as f:
        f.write(mode)


def output_scale():
    outputs = json.loads(subprocess.check_output(["niri", "msg", "--json", "outputs"]))
    return outputs[OUTPUT]["logical"]["scale"]


def set_scale(scale):
    subprocess.run(["niri", "msg", "output", OUTPUT, "scale", str(scale)], check=True, stdout=subprocess.DEVNULL)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--rounds", type=int, default=5)
    parser.add_argument("--seconds", type=int, default=60)
    parser.add_argument("--only")
    parser.add_argument("--keep-waybar", action="store_true", help="Waybar を止めずに測る")
    args = parser.parse_args()
    runs = conditions(os.path.abspath(args.root))
    if args.only:
        runs = [r for r in runs if r[0] in args.only.split(",")]
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))

    # 常用の壁紙と（--keep-waybar がなければ）Waybar を止め、終わったら同じコマンドで戻す。
    stopped = []
    for name in ("moonshade",) if args.keep_waybar else ("moonshade", "waybar"):
        for pid in subprocess.run(["pgrep", "-x", name], capture_output=True, text=True).stdout.split():
            stopped.append(read(f"/proc/{pid}/cmdline").strip("\0").split("\0"))
            os.kill(int(pid), signal.SIGTERM)
    # 小数の倍率に対応しないアプリ（mpvpaper）も出力と同じ解像度で描くように、倍率を 1 にそろえる。
    scale = output_scale()
    try:
        set_scale(1)
        set_charge("force-discharge")
        time.sleep(5)
        for i in range(args.rounds):
            order = runs[:]
            random.Random(182 + i).shuffle(order)
            for name, command in order:
                if int(read(f"{BATTERY}/capacity")) < 20:
                    sys.exit("battery is below 20%")
                with open(args.out + ".log", "a") as log:
                    log.write(f"== round {i + 1} {name}\n")
                    log.flush()
                    try:
                        result = measure(name, command, args.seconds, log)
                    except (OSError, RuntimeError) as e:
                        result = {"name": name, "error": str(e)}
                with open(args.out, "a") as f:
                    f.write(json.dumps({"round": i + 1, **result}) + "\n")
                time.sleep(2)
    finally:
        set_charge("auto")
        set_scale(scale)
        for command in stopped:
            subprocess.run(["niri", "msg", "action", "spawn", "--", *command], stdout=subprocess.DEVNULL)


if __name__ == "__main__":
    main()
