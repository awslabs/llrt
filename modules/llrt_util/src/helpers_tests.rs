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

#[tokio::test]
async fn promisify_rejects_on_sync_throw() {
    let result = run(r#"
        import { promisify } from 'util';
        export async function test() {
            function f(cb) { throw new Error("sync"); }
            try { await promisify(f)(); return "no"; } catch (e) { return e.message; }
        }
        "#)
    .await;
    assert_eq!(result, "sync");
}

#[tokio::test]
async fn callbackify_falsy_rejection_and_name() {
    let result = run(r#"
        import { callbackify } from 'util';
        export async function test() {
            async function foo() { return Promise.reject(null); }
            const cbf = callbackify(foo);
            const code = await new Promise((res) => cbf((err) => res(err.code)));
            return `${cbf.name}|${code}`;
        }
        "#)
    .await;
    assert_eq!(result, "fooCallbackified|ERR_FALSY_VALUE_REJECTION");
}

#[tokio::test]
async fn deprecate_supports_new() {
    let result = run(r#"
        import { deprecate } from 'util';
        export async function test() {
            globalThis.console = { error: () => {} };
            class A { constructor(v) { this.v = v; } }
            const D = deprecate(A, "old");
            const a = new D(5);
            return `${a.v}|${a instanceof A}`;
        }
        "#)
    .await;
    assert_eq!(result, "5|true");
}
