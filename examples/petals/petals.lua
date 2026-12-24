-- 舞う花びら。main.glsl の @lua から読まれ、iChannel のテクスチャーになる。clear を呼ばないので、
-- 花びらのないところは透明のまま残る。カーソルを近づけるとよけ、クリックすると散る。

local COUNT = 110
local sin, cos, pi = math.sin, math.cos, math.pi
local rnd = math.random
local petals = {}
local t = 0

local COLORS = {
  { 1.00, 0.72, 0.82 },
  { 0.98, 0.58, 0.74 },
  { 1.00, 0.88, 0.92 },
  { 0.80, 0.62, 0.98 },
}

local function spawn(p, x, y)
  p.x, p.y = x, y
  p.vx, p.vy = 0, 0
  p.depth = 0.35 + rnd() ^ 2 * 0.95 -- 大きいほど手前
  p.angle, p.spin = rnd() * 2 * pi, (rnd() - 0.5) * 1.6
  p.flip, p.flip_speed = rnd() * 2 * pi, 0.8 + rnd() * 1.6
  p.color = COLORS[rnd(#COLORS)]
  return p
end

function load()
  for i = 1, COUNT do
    petals[i] = spawn({}, rnd() * screen.w, rnd() * screen.h)
  end
end

function mousepressed(x, y)
  for _, p in ipairs(petals) do
    local dx, dy = p.x - x, p.y - y
    local d = math.sqrt(dx * dx + dy * dy) + 1
    local push = screen.h * 1.2 * math.exp(-d / (screen.h * 0.25))
    p.vx, p.vy = p.vx + dx / d * push, p.vy + dy / d * push
  end
end

function update(dt)
  t = t + dt
  local unit = screen.h / 1080
  for _, p in ipairs(petals) do
    -- 風。場所と時間でゆるやかに変わる。
    local gust = noise(p.x / screen.w * 2, p.y / screen.h * 2, t * 0.12)
    local wx = (-70 - 150 * gust) * p.depth * unit
    local wy = (45 + 45 * sin(p.flip)) * p.depth * unit
    if mouse.inside then
      local dx, dy = p.x - mouse.x, p.y - mouse.y
      local d2 = dx * dx + dy * dy
      local r = 140 * unit
      if d2 < r * r then
        local d = math.sqrt(d2) + 1
        wx, wy = wx + dx / d * 260 * unit, wy + dy / d * 260 * unit
      end
    end
    local k = math.min(1, dt * 2.5)
    p.vx, p.vy = p.vx + (wx - p.vx) * k, p.vy + (wy - p.vy) * k
    p.x, p.y = p.x + p.vx * dt, p.y + p.vy * dt
    p.angle, p.flip = p.angle + p.spin * dt, p.flip + p.flip_speed * dt
    -- 左か下へ出たら、右か上から入り直す。
    local m = 40 * unit
    if p.x < -m then
      spawn(p, screen.w + m, rnd() * screen.h)
    elseif p.y > screen.h + m then
      spawn(p, rnd() * screen.w * 1.2, -m)
    end
  end
end

function draw()
  local unit = screen.h / 1080
  for _, p in ipairs(petals) do
    local c = p.color
    local len = 17 * p.depth * unit
    -- 裏返りながら落ちるように、幅を変える。
    local wid = len * (0.18 + 0.42 * math.abs(cos(p.flip)))
    local light = 0.75 + 0.25 * sin(p.flip)
    push()
    translate(p.x, p.y)
    rotate(p.angle)
    color(c[1] * light, c[2] * light, c[3] * light, 0.55 + 0.4 * math.min(1, p.depth))
    ellipse(0, 0, len, wid)
    color(1, 1, 1, 0.35 * light)
    ellipse(len * 0.25, -wid * 0.2, len * 0.55, wid * 0.4)
    pop()
  end
end
