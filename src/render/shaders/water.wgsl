// Every horizontal water mesh supplies metres to the bed in uv.x and
// foam in extra.w. Phase is world-locked, including across mesh seams.
struct Water {
    color: vec3f,
    alpha: f32,
}

fn raw_depth(uv: vec2f) -> f32 { return textureSampleLevel(shadow_raw, nearest_smp, uv, 0.0).r; }

fn classic_water(in: VsOut, v: vec3f) -> Water {
    let t = g.eye.w;
    let p = in.world.xz;
    let a = noise(p * 0.055 + vec2f(t * 0.012, t * 0.008));
    let b = noise(p * 0.083 + vec2f(-t * 0.010, t * 0.013) + 0.37);
    let n = normalize(vec3f((a.r + b.g - 1.0) * 0.35, 1.0, (a.g + b.r - 1.0) * 0.35));
    // Metres of water below, which whoever built the mesh knows.
    let depth = in.uv.x;
    let shadow = sun_visibility(in.world, vec3f(0.0, 1.0, 0.0), 0.0);
    let light = mix(ambient_light(n) * 0.75, g.sun_color.rgb, shadow);

    let shallow = mix(mat.color.rgb * in.color.rgb, vec3f(0.35, 0.95, 0.85), 0.25);
    let deep = mat.color.rgb * in.color.rgb * mat.shade.rgb * 0.75;
    var c = mix(shallow, deep, smoothstep(0.1, 2.6, depth)) * light;

    // Web of light that drifts over the surface.
    let web = min(noise(p * 0.11 + a.rg * 0.10 + t * 0.010).b, noise(p * 0.13 - b.rg * 0.10 - t * 0.012).b);
    // Out at sea it would only flicker.
    c += light * vec3f(0.55, 0.85, 0.85) * smoothstep(0.20, 0.05, web) * 0.16 * smoothstep(110.0, 35.0, distance(in.world, g.eye.xyz));

    let r = reflect(-v, n);
    let sky = mix(sky_color(normalize(vec3f(r.x, abs(r.y) + 0.02, r.z))), ambient_light(n) * g.fog.rgb, g.player.w);
    let fresnel = 0.05 + 0.75 * pow(1.0 - max(dot(n, v), 0.0), 4.0);
    c = mix(c, sky, fresnel);
    let glint = pow(max(dot(r, g.sun_dir.xyz), 0.0), 220.0) * shadow;
    c += g.sun_color.rgb * smoothstep(0.25, 0.6, glint) * 2.5;

    // Shore foam: a solid edge plus rings that roll in.
    let ragged = a.g * 0.22 + b.r * 0.20;
    let edge = 1.0 - smoothstep(0.03, 0.07, depth - ragged * 0.3);
    let ring = smoothstep(0.80, 0.9, fract(depth * 1.6 + t * 0.22 + ragged)) * (1.0 - smoothstep(0.35, 1.25, depth));
    let foam = max(max(edge, ring * 0.75), smoothstep(0.62, 0.30, a.g + b.g * 0.4 + 0.35 - in.extra.w) * (0.35 + 0.65 * in.extra.w));
    c = mix(c, light * vec3f(0.94, 0.99, 1.0), foam * 0.9);
    let alpha = max(mix(0.45, 0.93, smoothstep(0.0, 2.2, depth)), max(foam * 0.95, fresnel));
    var o: Water;
    o.color = c;
    o.alpha = alpha * mat.color.a * in.color.a;
    return o;
}


// Blue-green absorption starts at the lens. Caustics cling to the stone
// instead of scrolling across the screen as she turns.
fn submerged(c: vec3f, p: vec3f, n: vec3f, dist: f32) -> vec3f {
    let k = g.water.x;
    let dye = exp(-vec3f(0.151, 0.059, 0.036) * min(20.0, dist));
    var lit = c * vec3f(0.82, 1.04, 1.11);
    if g.misc.y >= 1.0 {
        let t = g.eye.w * 0.026;
        let uv = p.xz * 0.098 + p.y * vec2f(0.017, -0.023);
        let a = noise(uv + t);
        let b = noise(uv * 1.26 - t * 0.8 + a.rg * 0.09);
        let caustic = 1.0 - smoothstep(0.036, 0.17, min(a.b, b.b));
        lit += vec3f(0.065, 0.17, 0.15) * caustic * (0.16 + 0.84 * max(0.0, n.y));
    }
    return mix(c, lit * dye + vec3f(0.009, 0.135, 0.185) * (1.0 - exp(-dist * 0.15)), k);
}

fn at_pixel(uv: vec2f) -> vec4f {
    return textureSampleLevel(opaque_scene, nearest_smp, clamp(uv, g.screen.zw, 1.0 - g.screen.zw), 0.0);
}

// The opaque scene stores radial distance, not device depth. March out
// from the water, bracketing the first crossing. Fade to sky at screen
// edges, in gaps behind foreground objects and beyond the local harbour.
fn mirror_ray(p: vec3f, r: vec3f, far_color: vec3f) -> vec3f {
    var step_len = 0.24;
    var d = step_len;
    var crossed = false;
    var pixel = vec2f(0.0);
    var error = 0.0;
    for (var i = 0; i < 18; i++) {
        let q = p + r * d;
        let clip = g.view_proj * vec4f(q, 1.0);
        if clip.w < 0.1 { return far_color; }
        pixel = clip.xy / clip.w * vec2f(0.5, -0.5) + 0.5;
        if any(abs(pixel - 0.5) > vec2f(0.5)) { return far_color; }
        error = distance(q, g.eye.xyz) - at_pixel(pixel).a;
        if !crossed && error >= 0.0 && error < step_len + 0.5 { crossed = true; }
        if crossed {
            if step_len < 0.08 { break; }
            step_len *= 0.5;
            d += select(step_len, -step_len, error > 0.0);
        } else {
            step_len *= 1.34;
            d += step_len;
            if d > 33.0 { return far_color; }
        }
    }
    if !crossed { return far_color; }
    let edge = min(pixel, 1.0 - pixel);
    let k = smoothstep(0.0, 0.10, min(edge.x, edge.y)) * (1.0 - smoothstep(0.12, 0.6, abs(error)));
    // A reflected edge often covers less than a pixel. Filter in screen
    // space only on a hit, with a short cross on the far side of the wave.
    let w = g.screen.zw * (0.8 + 0.073 * d);
    let offset = vec2f(w.x, w.y * 0.56);
    let mirror = textureSampleLevel(opaque_scene, smp, pixel, 0.0).rgb * 0.5
        + textureSampleLevel(opaque_scene, smp, pixel + offset, 0.0).rgb * 0.25
        + textureSampleLevel(opaque_scene, smp, pixel - offset, 0.0).rgb * 0.25;
    return mix(far_color, mirror, k * 0.91);
}

// Looking up through the interface. Outside the cone of transmitted
// daylight the underside reflects the pool. Narrow moving ribbons break
// the silhouette of the meniscus even in the cheapest preset.
fn underside(in: VsOut, v: vec3f) -> Water {
    let uv = in.world.xz * vec2f(0.21, 0.37);
    let t = g.eye.w;
    let a = noise(uv + t * vec2f(0.037, -0.014));
    let b = noise(uv.yx * 1.34 - t * vec2f(0.026, 0.018) + a.rg * 0.24);
    let n = normalize(vec3f((a.r + b.g - 1.0) * 0.24, 1.0, (a.g + b.r - 1.0) * 0.23));
    let window = smoothstep(0.55, 0.76, -dot(n, v));
    let crest = 1.0 - smoothstep(0.012, 0.098, abs(a.g + b.g - 1.0));
    let fade = 1.0 - smoothstep(4.0, 21.0, distance(g.eye.xyz, in.world));
    let light = mix(vec3f(0.025, 0.23, 0.30), vec3f(0.30, 0.83, 0.87), a.r * 0.48 + b.g * 0.28 + window * 0.24);
    let gleam = vec3f(0.40, 0.77, 0.69) * crest * (0.18 + b.r) * fade;
    let opacity = mix(0.93, 0.30, window) + 0.17 * crest * window;
    return Water(light + gleam, opacity * mat.color.a * in.color.a);
}

fn water(in: VsOut, v: vec3f) -> Water {
    if v.y < 0.0 { return underside(in, v); }
    if g.misc.y < 0.5 { return classic_water(in, v); }
    let p = in.world.xz;
    let t = g.eye.w;
    let dist = distance(g.eye.xyz, in.world);
    let near = 1.0 - smoothstep(12.0, 75.0, dist);
    let a = noise(p * vec2f(0.064, 0.13) + t * vec2f(0.011, -0.024));
    let b = noise(p * vec2f(0.14, 0.088) + t * vec2f(-0.021, 0.018));
    let ripple = vec2f(sin(dot(p, vec2f(1.4, 4.6)) - t * 2.4), cos(dot(p, vec2f(-3.0, 1.9)) - t * 2.1));
    var slope = (a.rg + b.gr - 1.0) * 0.095 + ripple * 0.019;
    var wake = 0.0;
    if g.misc.y >= 1.5 {
        let fine = noise(p * vec2f(0.28, 0.47) - t * 0.038 + a.rg * 0.09);
        slope += (fine.rg - 0.5) * 0.088 * near;
        let delta = p - g.player.xz;
        let radius = length(delta);
        let speed = smoothstep(0.13, 3.4, g.water.y);
        let k = (1.0 - smoothstep(0.25, 1.55 + speed, radius)) * (1.0 - smoothstep(1.6, 2.35, abs(in.world.y - g.player.y)));
        let crest = sin(radius * 13.0 - t * 6.2 + b.g * 2.6);
        slope += delta / max(0.1, radius) * k * crest * 0.068;
        wake = k * (0.25 + speed) * smoothstep(0.53, 1.0, crest) * (0.3 + fine.g);
    }
    // A bow wave opens into two broken crests. The fading, narrower
    // turbulent trail starts at the stern. Keep the foam in world space.
    if g.misc.y >= 1.5 && dot(g.wake.zw, g.wake.zw) > 0.0 {
        let length_half = length(g.wake.zw);
        let axis = g.wake.zw / length_half;
        let cross_axis = vec2f(-axis.y, axis.x);
        let rel = (p - g.wake.xy) / length_half;
        let aft = 1.0 - dot(rel, axis);
        let lateral = dot(rel, cross_axis);
        let band = abs(lateral) - 0.31 * aft - 0.07 * (a.g - 0.5);
        let reach = smoothstep(-0.03, 0.28, aft) * (1.0 - smoothstep(0.48, 3.45, aft));
        let wave = reach * (1.0 - smoothstep(0.003, 0.07 + 0.03 * aft, abs(band)));
        let turbulence = smoothstep(1.65, 2.04, aft) * (1.0 - smoothstep(2.1, 4.4, aft))
                       * (1.0 - smoothstep(0.025, 0.26, abs(lateral)));
        let froth = smoothstep(0.20, 0.82, a.r * 0.58 + b.g * 0.42);
        wake += (wave + turbulence * 0.8) * (0.32 + froth);
        slope += cross_axis * sign(lateral) * wave * (0.09 + 0.11 * cos(band * 94.0));
    }
    slope *= 0.24 + near * 0.76;
    let n = normalize(vec3f(slope.x, 1.0, slope.y));
    let r = reflect(-v, n);
    let shadow = sun_visibility(in.world, vec3f(0.0, 1.0, 0.0), 0.0);
    let sky = sky_color(normalize(vec3f(r.x, abs(r.y) + 0.02, r.z)));
    var bounce = mix(sky, g.fog.rgb * 0.54, g.player.w);
    let light = ambient_light(n) + g.sun_color.rgb * shadow * 0.48;
    var depth = max(0.0, in.uv.x);
    var bottom = vec3f(0.0);
    var transmission = 0.0;
    if g.misc.y > 2.5 {
        let uv = in.clip.xy * g.screen.zw;
        let here = at_pixel(uv);
        let thickness = max(0.0, here.a - dist);
        depth = min(depth, thickness * max(0.12, abs(v.y)));
        let offset = (g.view * vec4f(slope.x, 0.0, slope.y, 0.0)).xy * vec2f(1.0, -1.0);
        let ray = clamp(uv + offset * min(0.39, thickness / max(1.0, dist)), g.screen.zw, 1.0 - g.screen.zw);
        let safe = select(uv, ray, at_pixel(ray).a > dist + 0.08);
        let source = textureSampleLevel(opaque_scene, smp, safe, 0.0);
        bottom = source.rgb * exp(-vec3f(0.32, 0.078, 0.04) * min(12.0, thickness));
        transmission = 1.0 - smoothstep(0.0, 8.5, thickness);
        if dist < 65.0 && r.y > 0.0 {
            bounce = mirror_ray(in.world, r, bounce);
        }
    }
    let f = 1.0 - clamp(abs(dot(v, n)), 0.0, 1.0);
    let fresnel = 0.064 + 0.78 * f * f * f * f * f;
    let shallow = mix(mat.color.rgb * in.color.rgb, vec3f(0.13, 0.71, 0.60), 0.32);
    let deep = mix(shallow * mat.shade.rgb * 0.44, vec3f(0.006, 0.086, 0.123), 0.55);
    let dye = mix(shallow, deep, 1.0 - exp(-depth * 0.84));
    var c = mix(dye * light, bottom, transmission * 0.60);
    c = mix(c, bounce, min(0.95, fresnel + 0.16 * (1.0 - transmission)));
    let glint = max(0.0, dot(r, g.sun_dir.xyz));
    c += g.sun_color.rgb * (pow(glint, 510.0) * 3.0 + 0.22 * pow(glint, 85.0)) * shadow;
    if g.misc.y >= 1.5 {
        c += point_lights(in.world, n, 0.28, 0.0) * vec3f(0.18, 0.29, 0.34);
    }
    // Fade contact foam into broken ripples. At the swimmer the wake
    // takes its place, avoiding a band of white around the silhouette.
    let shore = smoothstep(0.35, 1.12, distance(p, g.player.xz));
    let froth = (1.0 - smoothstep(0.012, 0.115, depth - (a.g + b.r) * 0.052)) * shore;
    let flecks = smoothstep(0.61, 0.94, in.extra.w + 0.46 - b.g * 0.6 - a.g * 0.21);
    let foam = clamp(max(froth * (1.0 - a.b), flecks * in.extra.w) + wake, 0.0, 1.0);
    c = mix(c, light * vec3f(0.82, 0.98, 1.0), foam * 0.76);
    var alpha = max(foam, max(fresnel, 0.37 + 0.45 * smoothstep(0.05, 3.5, depth)));
    if g.misc.y > 2.5 { alpha = 0.91; }
    return Water(c, alpha * mat.color.a * in.color.a);
}
