-- 計測用の geometry。examples/geometry.lua から、点の初期位置と速度を固定の表にし、マウスの線を除いたもの。
-- geometry.glsl と同じ表・同じ式で、同じ絵を描く。
-- @moonshade 1

-- x, y, vx, vy（位置は画面に対する割合、左下が原点）
local POINTS = {
  { 0.4521, 0.2335, 0.4214, -0.1514 },
  { 0.2841, 0.7846, -0.2330, 0.1284 },
  { 0.4631, 0.9342, -0.4066, -0.2867 },
  { 0.7593, 0.0287, 0.1930, -0.4020 },
  { 0.5704, 0.7261, -0.3402, -0.2750 },
  { 0.6622, 0.8031, 0.2587, -0.2653 },
  { 0.4576, 0.1296, 0.0323, 0.1453 },
  { 0.6786, 0.1651, -0.1203, 0.2701 },
  { 0.9199, 0.4781, 0.3645, -0.0088 },
  { 0.4362, 0.6022, -0.1309, -0.2480 },
  { 0.9031, 0.7331, 0.1972, -0.0772 },
  { 0.4552, 0.2006, -0.2630, -0.4723 },
  { 0.9417, 0.8798, -0.4785, 0.2274 },
  { 0.5777, 0.5455, -0.4600, 0.3607 },
  { 0.2795, 0.7037, -0.4231, 0.0087 },
  { 0.7381, 0.2606, -0.3674, -0.1796 },
  { 0.5895, 0.3950, 0.3596, -0.1261 },
  { 0.6261, 0.6645, 0.1230, 0.4439 },
  { 0.0246, 0.8942, 0.2633, -0.2479 },
  { 0.8164, 0.6391, 0.1028, 0.0398 },
  { 0.4154, 0.6453, -0.4880, -0.4725 },
  { 0.9958, 0.3110, -0.2838, 0.1489 },
  { 0.0872, 0.5278, -0.1503, -0.2048 },
  { 0.3242, 0.1147, 0.0931, 0.3691 },
  { 0.6757, 0.0969, 0.4285, -0.4606 },
}
local N = #POINTS
local RADIUS = 1.8        -- 点の半径（ピクセル）
local LINE_WIDTH = 1.2    -- 線の太さ（ピクセル）
local LINE_THRESH = 0.6   -- 線を引く距離（画面の高さに対する割合）
local SPEED = 2.0
local MAX_LINES = 5       -- 1 点から引く線の上限

local sqrt = math.sqrt
local t = 0
local xs, ys = {}, {}

function update(dt)
  t = t + dt
end

function draw()
  local w, h = screen.w, screen.h
  local thresh = LINE_THRESH * h
  local step = t * SPEED / h

  clear(0.039, 0.039, 0.039)
  blend("add")
  for i = 1, N do
    local p = POINTS[i]
    xs[i] = (p[1] + p[3] * step) % 1 * w
    ys[i] = (1 - (p[2] + p[4] * step) % 1) * h
  end
  for i = 1, N do
    local ax, ay = xs[i], ys[i]
    color(0.773, 0.784, 0.776, 0.5)
    circle(ax, ay, RADIUS)
    local count = 0
    for j = i + 1, N do
      local bx, by = xs[j], ys[j]
      local d = sqrt((ax - bx) ^ 2 + (ay - by) ^ 2)
      if d < thresh then
        color(0.773, 0.784, 0.776, (1 - d / thresh) * 0.5)
        line(ax, ay, bx, by, LINE_WIDTH)
        count = count + 1
        if count >= MAX_LINES then break end
      end
    end
  end
end
