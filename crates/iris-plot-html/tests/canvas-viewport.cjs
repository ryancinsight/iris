"use strict";
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");
const { test } = require("node:test");

const script = readFileSync(join(__dirname, "../src/backend/canvas.js"), "utf8");

function runCanvas(plot, zoom = true) {
    const handlers = {};
    const labels = [];
    const fills = [];
    const status = {};
    const callbacks = [];
    const context = new Proxy({
        fillText: label => labels.push(label),
        fill() { fills.push(this.fillStyle); },
        createLinearGradient: () => ({ addColorStop() {} }),
    }, { get: (target, key) => target[key] ?? (() => {}) });
    const canvas = {
        getContext: () => context,
        getBoundingClientRect: () => ({ left: 0, top: 0, width: 600, height: 400 }),
        addEventListener: (name, fn) => { handlers[name] = fn; },
    };
    const elements = {
        data: { textContent: JSON.stringify(plot) }, plot: canvas, status, title: {},
        reset: { addEventListener() {} },
    };
    runInNewContext(script, {
        document: { getElementById: id => elements[id] },
        window: { requestAnimationFrame: fn => callbacks.push(fn) },
        ResizeObserver: class { observe() {} },
    });
    function draw() {
        labels.length = 0;
        fills.length = 0;
        callbacks.shift()();
    }
    draw();
    // Zoom out around the lower-left corner, leaving the plot origin fixed.
    if (zoom) {
        handlers.wheel({ clientX: 82, clientY: 351, deltaY: 1000, preventDefault() {} });
        draw();
    }
    return { handlers, labels, status, fills };
}

test("zoomed-out ticks and hover keep representable large coordinates", () => {
    const { handlers, labels, status } = runCanvas({
        kind: "lines", title: "", labels: ["X", "Y"], x_bounds: [1e308, 1.1e308],
        y_bounds: [0, 1], series: [],
    });
    assert.ok(labels.includes("1.3000e+308"));
    handlers.pointermove({ clientX: 82 + 0.6 * (580 - 82), clientY: 351 });
    assert.equal(status.textContent, "X 1.3000e+308 · Y 0.0000");
});

test("unrepresentable heatmap hover cannot report a cell value", () => {
    const { handlers, labels, status } = runCanvas({
        kind: "heatmap", title: "", labels: ["X", "Y"], x: [1.5e308], y: [0.5],
        x_edges: [1.3e308, 1.7e308], y_edges: [0, 1], values: [42],
        scale: { label: "Value", bounds: [0, 42], colors: [[0, 0, 0, 255], [255, 255, 255, 255]] },
    });
    assert.ok(labels.includes("Unavailable"));
    handlers.pointermove({ clientX: 82 + 0.6 * (509 - 82), clientY: 351 });
    assert.equal(status.textContent, "X Unavailable · Y 0.0000");
    handlers.pointermove({ clientX: 82 + 0.1 * (509 - 82), clientY: 318 });
    assert.match(status.textContent, /Value 42\.000$/);
});

test("overlapping scatter markers paint and select the camera-facing point", () => {
    // Camera faces from the negative rotated y side and from below at its default pitch.
    // Build the view normal from the cross product of right and screen-up.
    const yaw = -0.6, pitch = 0.4;
    const right = [Math.cos(yaw), -Math.sin(yaw), 0];
    const up = [-Math.sin(yaw) * Math.sin(pitch), -Math.cos(yaw) * Math.sin(pitch), Math.cos(pitch)];
    const near = right.map((_, i) => {
        const a = (i + 1) % 3, b = (i + 2) % 3;
        return right[a] * up[b] - right[b] * up[a];
    });
    const far = near.map(value => -value);
    const { handlers, status, fills } = runCanvas({
        kind: "scatter", title: "", labels: ["X", "Y", "Z"], bounds: [[-1, 1], [-1, 1], [-1, 1]],
        points: [near, far], relative_spans: [1, 1, 1],
        markers: {
            radius: 4, values: [1, 0],
            scale: { label: "Marker", bounds: [0, 1], colors: [[10, 20, 30, 255], [90, 80, 70, 255]] },
        },
    }, false);
    assert.deepEqual(fills, ["rgba(10,20,30,1)", "rgba(90,80,70,1)"]);
    handlers.pointermove({ clientX: (82 + 509) / 2, clientY: (32 + 351) / 2 });
    assert.match(status.textContent, /Marker 1\.0000$/);
});
