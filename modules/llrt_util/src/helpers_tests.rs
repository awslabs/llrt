// Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0
use llrt_test::{call_test, test_async_with, ModuleEvaluator};

use crate::UtilModule;

async fn run(js: &'static str) -> String {
    let out = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let out2 = out.clone();
    test_async_with(move |ctx| {
        let out = out2.clone();
        Box::pin(async move {
            crate::init(&ctx).unwrap();
            ModuleEvaluator::eval_rust::<UtilModule>(ctx.clone(), "util")
                .await
                .unwrap();
            let module = ModuleEvaluator::eval_js(ctx.clone(), "test", js)
                .await
                .unwrap();
            let result = call_test::<String, _>(&ctx, &module, ()).await;
            *out.lock().unwrap() = result;
        })
    })
    .await;
    let r = out.lock().unwrap().clone();
    r
}

#[tokio::test]
async fn promisify_resolves_and_rejects() {
    let result = run(r#"
        import { promisify } from 'util';
        export async function test() {
            const ctx = { base: 10 };
            function add(a, b, cb) { cb(null, this.base + a + b); }
            function fail(cb) { cb(new Error("boom")); }
            const v = await promisify(add).call(ctx, 1, 2);
            let msg;
            try { await promisify(fail)(); } catch (e) { msg = e.message; }
            return `${v}|${msg}`;
        }
        "#)
    .await;
    assert_eq!(result, "13|boom");
}

#[tokio::test]
async fn promisify_custom_symbol() {
    let result = run(r#"
        import { promisify } from 'util';
        export async function test() {
            function f() {}
            const custom = () => Promise.resolve("custom");
            f[promisify.custom] = custom;
            const p = promisify(f);
            return `${p === custom}|${await p()}`;
        }
        "#)
    .await;
    assert_eq!(result, "true|custom");
}

#[tokio::test]
async fn callbackify_calls_back() {
    let result = run(r#"
        import { callbackify } from 'util';
        export async function test() {
            const ok = await new Promise((res) =>
                callbackify(async (a) => a * 2)(21, (err, v) => res(`${err}|${v}`)));
            const bad = await new Promise((res) =>
                callbackify(async () => { throw new Error("x"); })((err) => res(err.message)));
            return `${ok}|${bad}`;
        }
        "#)
    .await;
    assert_eq!(result, "null|42|x");
}

#[tokio::test]
async fn deprecate_wraps_function() {
    let result = run(r#"
        import { deprecate } from 'util';
        export async function test() {
            const warnings = [];
            globalThis.console = { error: (m) => warnings.push(m) };
            const f = deprecate((a) => a + 1, "old", "DEP0000");
            return `${f(1)}|${f(2)}|${warnings.length}`;
        }
        "#)
    .await;
    assert_eq!(result, "2|3|1");
}
