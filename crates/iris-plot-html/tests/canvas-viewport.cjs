"use strict";
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { runInNewContext } = require("node:vm");
const { test } = require("node:test");

const script = readFileSync(join(__dirname, "../src/backend/canvas.js"), "utf8");

function runCanvas(plot) {
    const handlers = {};
    const labels = [];
    const status = {};
    const callbacks = [];
    const context = new Proxy({
        fillText: label => labels.push(label),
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
        callbacks.shift()();
    }
    draw();
    // Zoom out around the lower-left corner, leaving the plot origin fixed.
    handlers.wheel({ clientX: 82, clientY: 351, deltaY: 1000, preventDefault() {} });
    draw();
    return { handlers, labels, status };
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
