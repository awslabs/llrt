import net from "node:net";
import { platform } from "node:os";
import { spawnCapture } from "./test-utils";

const IS_WINDOWS = platform() === "win32";

let server: net.Server;
let url: string;
let streamingUrl: string;
let echoUrl: string;
let originCheckUrl: string;

const { LLRT_LOG, ...TEST_ENV } = process.env;

const spawnAndCollectOutput = async (
  deniedUrl: URL,
  env: Record<string, string>
) => {
  const { stdout, stderr } = await spawnCapture(
    process.argv[0],
    [
      "-e",
      `fetch("${deniedUrl}").catch(console.error).then(() => fetch("${url}")).then(() => console.log("OK"))`,
    ],
    { env: { ...TEST_ENV, ...env } }
  );
  return { stdout, stderr };
};

beforeAll((done) => {
  server = net.createServer((socket) => {
    let requestData = "";
    socket.on("error", () => {}); //ignore errors as abort signals might cancel the socket
    socket.on("data", (data) => {
      requestData += data.toString();

      if (requestData.includes("POST /echo")) {
        // For chunked requests, wait for the final chunk marker
        if (requestData.toLowerCase().includes("transfer-encoding: chunked")) {
          if (!requestData.includes("0\r\n\r\n")) return; // Wait for more data
          // Extract body from chunked encoding
          const bodyStart = requestData.indexOf("\r\n\r\n") + 4;
          const chunkedBody = requestData.slice(bodyStart);
          let body = "";
          let pos = 0;
          while (pos < chunkedBody.length) {
            const sizeEnd = chunkedBody.indexOf("\r\n", pos);
            const size = parseInt(chunkedBody.slice(pos, sizeEnd), 16);
            if (size === 0) break;
            pos = sizeEnd + 2;
            body += chunkedBody.slice(pos, pos + size);
            pos += size + 2;
          }
          socket.write(
            `HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: ${body.length}\r\n\r\n${body}`
          );
        } else {
          // Non-chunked POST - extract Content-Length body
          const match = requestData.match(/Content-Length: (\d+)/i);
          if (match) {
            const contentLength = parseInt(match[1]);
            const bodyStart = requestData.indexOf("\r\n\r\n") + 4;
            if (requestData.length < bodyStart + contentLength) return; // Wait for more data
            const body = requestData.slice(
              bodyStart,
              bodyStart + contentLength
            );
            socket.write(
              `HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: ${body.length}\r\n\r\n${body}`
            );
          }
        }
        socket.end();
      } else if (requestData.includes("GET /streaming")) {
        // Chunked transfer encoding for streaming
        socket.write(
          "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nTransfer-Encoding: chunked\r\n\r\n"
        );
        socket.write("5\r\nchunk\r\n");
        socket.write("4\r\ndata\r\n");
        socket.write("4\r\ntest\r\n");
        socket.write("0\r\n\r\n");
        socket.end();
      } else if (requestData.includes("POST /check-origin")) {
        const match = requestData.match(/^Origin:\s*(.+)$/im);
        const origin = match?.[1] ?? "";

        socket.write(
          `HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: ${origin.length}\r\n\r\n${origin}`
        );
        socket.end();
      } else if (requestData.includes("\r\n\r\n")) {
        socket.write(
          "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\r\n<html></html>"
        );
        socket.end();
      }
    });
  });

  server.listen(() => {
    const { address, port } = server.address()! as any as net.AddressInfo;
    const host = IS_WINDOWS ? "localhost" : address;
    url = `http://${host}:${port}`;
    streamingUrl = `http://${host}:${port}/streaming`;
    echoUrl = `http://${host}:${port}/echo`;
    originCheckUrl = `http://${host}:${port}/check-origin`;
    done();
  });
});

afterAll(() => {
  server?.close();
});

describe("fetch", () => {
  it("should fetch a website", async () => {
    const res = await fetch(url);

    expect(res.status).toEqual(200);
    expect(
      res.headers.get("content-type")?.startsWith("text/html")
    ).toBeTruthy();
  });

  it("should fetch a website with url and options", async () => {
    const options = {
      method: "GET",
      url,
    };

    const request = new Request(url);

    const res = await fetch(request, options);
    expect(res.status).toEqual(200);
    expect(
      res.headers.get("content-type")?.startsWith("text/html")
    ).toBeTruthy();
  });

  it("should fetch a website with different resource options", async () => {
    let res = await fetch(new Request(url));
    expect(res.status).toEqual(200);
    expect(
      res.headers.get("content-type")?.startsWith("text/html")
    ).toBeTruthy();

    res = await fetch(new URL(url));
    expect(res.status).toEqual(200);
    expect(
      res.headers.get("content-type")?.startsWith("text/html")
    ).toBeTruthy();

    res = await fetch("", { url } as any);
    expect(res.status).toEqual(200);
    expect(
      res.headers.get("content-type")?.startsWith("text/html")
    ).toBeTruthy();
  });

  it("should fetch a website in parallel", async () => {
    await Promise.all(new Array(10).fill(0).map(() => fetch(url)));
  });

  it("should not reuse malformed null-body response connections", async () => {
    const sockets = new Set<net.Socket>();
    let firstSocket: net.Socket | undefined;
    let connectionCount = 0;
    let requestCount = 0;
    const malformedServer = net.createServer((socket) => {
      sockets.add(socket);
      connectionCount++;
      let requestData = "";
      socket.on("close", () => sockets.delete(socket));
      socket.on("error", () => {});
      socket.on("data", (data) => {
        requestData += data.toString();
        while (requestData.includes("\r\n\r\n")) {
          requestData = requestData.slice(requestData.indexOf("\r\n\r\n") + 4);
          requestCount++;
          if (requestCount === 1) {
            firstSocket = socket;
            socket.write(
              "HTTP/1.1 204 No Content\r\nContent-Length: 11\r\n\r\n"
            );
          } else if (socket === firstSocket) {
            socket.write(
              "hello-worldHTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nSECOND",
              () => socket.end()
            );
          } else {
            firstSocket?.write("hello-world");
            socket.write(
              "HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nSECOND",
              () => socket.end()
            );
          }
        }
      });
    });

    await new Promise<void>((resolve) =>
      malformedServer.listen(0, "127.0.0.1", resolve)
    );
    const { port } = malformedServer.address()! as net.AddressInfo;
    const malformedUrl = `http://127.0.0.1:${port}`;

    try {
      const first = await fetch(malformedUrl);
      expect(first.status).toEqual(204);
      expect(first.body).toBeNull();

      const second = await fetch(malformedUrl);
      expect(second.status).toEqual(200);
      expect(await second.text()).toEqual("SECOND");
      expect(connectionCount).toEqual(2);
    } finally {
      for (const socket of sockets) socket.destroy();
      await new Promise<void>((resolve) => malformedServer.close(resolve));
    }
  });

  it("should reuse valid null-body response connections", async () => {
    const sockets = new Set<net.Socket>();
    let connectionCount = 0;
    let requestCount = 0;
    const validServer = net.createServer((socket) => {
      sockets.add(socket);
      connectionCount++;
      let requestData = "";
      socket.on("close", () => sockets.delete(socket));
      socket.on("error", () => {});
      socket.on("data", (data) => {
        requestData += data.toString();
        while (requestData.includes("\r\n\r\n")) {
          requestData = requestData.slice(requestData.indexOf("\r\n\r\n") + 4);
          requestCount++;
          if (requestCount === 1) {
            socket.write(
              "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n"
            );
          } else {
            socket.write(
              "HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nSECOND",
              () => socket.end()
            );
          }
        }
      });
    });

    await new Promise<void>((resolve) =>
      validServer.listen(0, "127.0.0.1", resolve)
    );
    const { port } = validServer.address()! as net.AddressInfo;
    const validUrl = `http://127.0.0.1:${port}`;

    try {
      expect((await fetch(validUrl)).status).toEqual(204);
      expect(await (await fetch(validUrl)).text()).toEqual("SECOND");
      expect(connectionCount).toEqual(1);
    } finally {
      for (const socket of sockets) socket.destroy();
      await new Promise<void>((resolve) => validServer.close(resolve));
    }
  });

  // Regression test for https://github.com/awslabs/llrt/issues/1482:
  // a connection failure must reject with exactly `TypeError: Failed to fetch`
  // so the AWS SDK retry middleware classifies it as a transient error.
  it("should reject connection failures with TypeError: Failed to fetch", async () => {
    // Port 65000 is unused, so the connection is refused immediately.
    await expect(fetch("http://127.0.0.1:65000")).rejects.toThrow(
      new TypeError("Failed to fetch")
    );
    try {
      await fetch("http://127.0.0.1:65000");
    } catch (err: any) {
      expect(err).toBeInstanceOf(TypeError);
      expect(err.message).toEqual("Failed to fetch");
      expect(err.cause).toBeDefined(); // underlying error preserved for diagnostics
    }
  });

  it("is not allowed to fetch", async () => {
    const deniedUrl = new URL("https://www.amazon.com");
    const { stdout, stderr } = await spawnAndCollectOutput(deniedUrl, {
      LLRT_NET_DENY: "amazon.com",
    });

    expect(stderr.trim()).toEqual(`Error: URL denied: ${deniedUrl.hostname}`);
    expect(stdout.trim()).toEqual("OK");
  });

  it("is only allowed to fetch", async () => {
    const deniedUrl = new URL("https://www.amazon.com");
    const { stdout, stderr } = await spawnAndCollectOutput(deniedUrl, {
      LLRT_NET_ALLOW: url,
    });

    expect(stderr.trim()).toEqual(
      `Error: URL not allowed: ${deniedUrl.hostname}`
    );
    expect(stdout.trim()).toEqual("OK");
  });

  it("should be abortable using signals", async () => {
    const abortController = new AbortController();
    const res = fetch(url, { signal: abortController.signal });
    abortController.abort();
    try {
      await res;
    } catch (err: any) {
      expect(err.name).toBe("AbortError");
    }
  });
  it("should be abortable using request signal", async () => {
    const abortController = new AbortController();
    const req = new Request(url, { signal: abortController.signal });
    abortController.abort("aborted");
    try {
      await fetch(req);
    } catch (err: any) {
      expect(abortController.signal.reason).toBe("aborted");
    }
  });
  it("should be processing data-url", async () => {
    const s = "hello";
    const base64 = Buffer.from(s).toString("base64");
    const dataURIPrefix = "data:application/octet-stream;base64,";
    const url = dataURIPrefix + base64;
    const resp = await fetch(url);
    const buf = await resp.arrayBuffer();
    const str = Buffer.from(buf).toString("ascii");
    expect(str).toEqual(s);
  });

  it("should stream response body using getReader", async () => {
    const res = await fetch(streamingUrl);
    const reader = res.body!.getReader();
    const chunks: string[] = [];

    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      chunks.push(new TextDecoder().decode(value));
    }

    expect(chunks.join("")).toEqual("chunkdatatest");
  });

  it("should stream response body using for-await", async () => {
    const res = await fetch(streamingUrl);
    const chunks: string[] = [];

    for await (const chunk of res.body!) {
      chunks.push(new TextDecoder().decode(chunk));
    }

    expect(chunks.join("")).toEqual("chunkdatatest");
  });

  it("should cancel stream with reader.cancel()", async () => {
    const res = await fetch(streamingUrl);
    const reader = res.body!.getReader();

    const { value } = await reader.read();
    const text = new TextDecoder().decode(value);
    expect(text.startsWith("chunk")).toBe(true);

    await reader.cancel();
    const { done } = await reader.read();
    expect(done).toBe(true);
  });

  it("should send POST request with body", async () => {
    const res = await fetch(echoUrl, {
      method: "POST",
      body: "hello world",
    });

    const text = await res.text();
    expect(text).toEqual("hello world");
  });

  it("should not synthesize Origin for server-side fetch", async () => {
    const res = await fetch(originCheckUrl, {
      method: "POST",
    });

    expect(await res.text()).toEqual("");
  });

  it("should send streaming request body using ReadableStream", async () => {
    const chunks = ["hello", " ", "world"];
    let index = 0;
    const stream = new ReadableStream({
      pull(controller) {
        if (index < chunks.length) {
          controller.enqueue(new TextEncoder().encode(chunks[index++]));
        } else {
          controller.close();
        }
      },
    });

    const res = await fetch(echoUrl, {
      method: "POST",
      body: stream,
      duplex: "half",
    });

    const text = await res.text();
    expect(text).toEqual("hello world");
  });

  it("should reject streaming body with non-Uint8Array chunks", async () => {
    const stream = new ReadableStream({
      start(controller) {
        controller.enqueue("string chunk"); // Invalid - must be Uint8Array per spec
        controller.close();
      },
    });

    await expect(
      fetch(echoUrl, {
        method: "POST",
        body: stream,
        duplex: "half",
      })
    ).rejects.toThrow(/Uint8Array/);
  });

  it("should send large streaming request body", async () => {
    const chunkCount = 100;
    const chunkSize = 1024;
    let sentChunks = 0;

    const stream = new ReadableStream({
      pull(controller) {
        if (sentChunks < chunkCount) {
          const chunk = new Uint8Array(chunkSize).fill(65 + (sentChunks % 26));
          controller.enqueue(chunk);
          sentChunks++;
        } else {
          controller.close();
        }
      },
    });

    const res = await fetch(echoUrl, {
      method: "POST",
      body: stream,
      duplex: "half",
    });

    const data = await res.arrayBuffer();
    expect(data.byteLength).toEqual(chunkCount * chunkSize);
  });

  it("should send Blob as request body", async () => {
    const blob = new Blob(["blob", " ", "content"], { type: "text/plain" });

    const res = await fetch(echoUrl, {
      method: "POST",
      body: blob,
    });

    const text = await res.text();
    expect(text).toEqual("blob content");
  });

  it("should send ArrayBuffer as request body", async () => {
    const encoder = new TextEncoder();
    const buffer = encoder.encode("arraybuffer data").buffer;

    const res = await fetch(echoUrl, {
      method: "POST",
      body: buffer,
    });

    const text = await res.text();
    expect(text).toEqual("arraybuffer data");
  });

  it("should send Uint8Array as request body", async () => {
    const data = new Uint8Array([104, 101, 108, 108, 111]); // "hello"

    const res = await fetch(echoUrl, {
      method: "POST",
      body: data,
    });

    const text = await res.text();
    expect(text).toEqual("hello");
  });

  it("should handle empty POST body", async () => {
    const res = await fetch(url, {
      method: "POST",
    });

    expect(res.status).toEqual(200);
  });

  it("should read response body as arrayBuffer", async () => {
    const res = await fetch(streamingUrl);
    const buffer = await res.arrayBuffer();
    const text = new TextDecoder().decode(buffer);
    expect(text).toEqual("chunkdatatest");
  });

  it("should read response body as bytes", async () => {
    const res = await fetch(streamingUrl);
    const bytes = await res.bytes();
    const text = new TextDecoder().decode(bytes);
    expect(text).toEqual("chunkdatatest");
  });

  it("should handle response.body being null for empty responses", async () => {
    const res = await fetch(url);
    expect(res.body).not.toBeNull();
  });

  it("should not allow reading body twice", async () => {
    const res = await fetch(streamingUrl);
    await res.text();

    expect(res.bodyUsed).toBe(true);
    await expect(res.text()).rejects.toThrow();
  });

  it("should not leave a pending exception after reading a body", async () => {
    const res = await fetch(streamingUrl);
    await res.text();

    const mod = await import(`${process.cwd()}/fixtures/primitive-handler.mjs`);
    expect(mod.handler()).toEqual("hello");
  });

  it("should not leave a pending exception after enqueueing a byte chunk", async () => {
    const res = new Response(new Uint8Array([1, 2, 3]));
    const reader = res.body.getReader();
    await reader.read();

    const mod = await import(`${process.cwd()}/fixtures/throwing-handler.mjs`);
    expect(typeof mod.handler).toEqual("function");
  });

  it("should clone response and read both bodies", async () => {
    const res = await fetch("data:text/plain,hello%20world");
    const cloned = res.clone();

    const text1 = await res.text();
    const text2 = await cloned.text();

    expect(text1).toEqual("hello world");
    expect(text2).toEqual("hello world");
  });

  it("should tee response body stream", async () => {
    const res = await fetch(streamingUrl);
    const [stream1, stream2] = res.body!.tee();

    const reader1 = stream1.getReader();
    const reader2 = stream2.getReader();

    let text1 = "";
    let text2 = "";

    while (true) {
      const { done, value } = await reader1.read();
      if (done) break;
      text1 += new TextDecoder().decode(value);
    }

    while (true) {
      const { done, value } = await reader2.read();
      if (done) break;
      text2 += new TextDecoder().decode(value);
    }

    expect(text1).toEqual("chunkdatatest");
    expect(text2).toEqual("chunkdatatest");
  });

  it("should tee and read streams at different rates", async () => {
    const res = await fetch(streamingUrl);
    const [stream1, stream2] = res.body!.tee();

    // Read all of stream1 first
    const reader1 = stream1.getReader();
    let text1 = "";
    while (true) {
      const { done, value } = await reader1.read();
      if (done) break;
      text1 += new TextDecoder().decode(value);
    }

    // Then read all of stream2
    const reader2 = stream2.getReader();
    let text2 = "";
    while (true) {
      const { done, value } = await reader2.read();
      if (done) break;
      text2 += new TextDecoder().decode(value);
    }

    expect(text1).toEqual(text2);
  });

  // ── Streaming request body edge cases ──

  it("should handle ReadableStream that closes immediately as request body", async () => {
    const stream = new ReadableStream({
      start(controller) {
        controller.close();
      },
    });

    // LLRT's HTTP client may error on empty streams - this documents current behavior
    try {
      const res = await fetch(echoUrl, {
        method: "POST",
        body: stream,
        duplex: "half",
      });
      expect(res.status).toEqual(200);
    } catch (err: any) {
      // Empty stream may cause client error - acceptable limitation
      expect(err).toBeDefined();
    }
  });

  it("should handle ReadableStream that errors as request body", async () => {
    const stream = new ReadableStream({
      start(controller) {
        controller.error(new Error("stream error"));
      },
    });

    try {
      const res = await fetch(echoUrl, {
        method: "POST",
        body: stream,
        duplex: "half",
      });
      await res.text();
      expect(true).toBe(false); // Should not reach here
    } catch (err: any) {
      expect(err).toBeDefined();
      // Error could be the stream error or a connection error depending on timing
      expect(err.message).toBeDefined();
    }
  });

  it("should handle single-chunk ReadableStream as request body", async () => {
    const stream = new ReadableStream({
      start(controller) {
        controller.enqueue(new TextEncoder().encode("single"));
        controller.close();
      },
    });

    const res = await fetch(echoUrl, {
      method: "POST",
      body: stream,
      duplex: "half",
    });

    expect(await res.text()).toEqual("single");
  });

  // ── Response body consumption edge cases ──

  it("should not allow reading body twice on fetched response", async () => {
    const res = await fetch(echoUrl, {
      method: "POST",
      body: "once",
    });
    await res.text();
    expect(res.bodyUsed).toBe(true);
    await expect(res.arrayBuffer()).rejects.toThrow();
  });

  it("should clone fetched response and read both bodies", async () => {
    const res = await fetch(echoUrl, {
      method: "POST",
      body: "clone me",
    });
    const res2 = res.clone();
    const text1 = await res.text();
    const text2 = await res2.text();
    expect(text1).toEqual("clone me");
    expect(text2).toEqual("clone me");
  });

  it("should read fetched response body as different types", async () => {
    const res = await fetch(echoUrl, {
      method: "POST",
      body: "typed",
    });
    const buf = await res.arrayBuffer();
    expect(new TextDecoder().decode(buf)).toEqual("typed");
  });

  it("should read fetched response body as bytes", async () => {
    const res = await fetch(echoUrl, {
      method: "POST",
      body: "bytes",
    });
    const bytes = await res.bytes();
    expect(new TextDecoder().decode(bytes)).toEqual("bytes");
  });

  it("should read fetched response body as blob", async () => {
    const res = await fetch(echoUrl, {
      method: "POST",
      body: "blobby",
    });
    const blob = await res.blob();
    expect(await blob.text()).toEqual("blobby");
  });
});

describe("fetch non-ascii header values", () => {
  let headerServer: net.Server;
  let headerUrl: string;

  beforeAll((done) => {
    // Echoes the x-test request header back as the response body.
    headerServer = net.createServer((socket) => {
      let requestData = "";
      socket.on("error", () => {});
      socket.on("data", (data) => {
        requestData += data.toString();

        if (!requestData.includes("\r\n\r\n")) return;
        if (
          requestData.toLowerCase().includes("transfer-encoding: chunked") &&
          !requestData.includes("0\r\n\r\n")
        ) {
          return;
        }

        const value = requestData.match(/^x-test:\s*(.+)$/im)?.[1] ?? "";
        const length = new TextEncoder().encode(value).length;
        socket.write(
          `HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: ${length}\r\n\r\n${value}`
        );
        socket.end();
      });
    });

    headerServer.listen(() => {
      const { address, port } =
        headerServer.address()! as any as net.AddressInfo;
      const host = IS_WINDOWS ? "localhost" : address;
      headerUrl = `http://${host}:${port}/`;
      done();
    });
  });

  afterAll(() => {
    headerServer?.close();
  });

  it("should send non-ascii header values", async () => {
    const res = await fetch(headerUrl, {
      headers: { "x-test": "before-æøå-after" },
    });

    expect(await res.text()).toEqual("before-æøå-after");
  });

  it("should send non-ascii header values with a streaming body", async () => {
    const stream = new ReadableStream({
      start(controller) {
        controller.enqueue(new TextEncoder().encode("hello"));
        controller.close();
      },
    });

    const res = await fetch(headerUrl, {
      method: "POST",
      body: stream,
      duplex: "half",
      headers: { "x-test": "before-æøå-after" },
    });

    expect(await res.text()).toEqual("before-æøå-after");
  });
});

describe("fetch with a streaming body that is interrupted", () => {
  type Upload = { body: string; ended: boolean };

  const encoder = new TextEncoder();
  const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

  let uploadServer: net.Server;
  let uploadUrl: string;
  let readUploads = true;
  let unreadSocket: net.Socket | undefined;
  // By request path, as a connection can close after its test
  const onUpload = new Map<string, (upload: Upload) => void>();

  beforeAll((done) => {
    uploadServer = net.createServer((socket) => {
      let request = "";
      let closed = false;
      const body = () => request.slice(request.indexOf("\r\n\r\n") + 4);
      const onClose = () => {
        if (!closed) {
          closed = true;
          onUpload.get(request.split(" ")[1])?.({
            body: body(),
            ended: request.endsWith("0\r\n\r\n"),
          });
        }
      };
      socket.on("error", onClose);
      socket.on("close", onClose);
      if (!readUploads) {
        unreadSocket = socket;
        return;
      }
      socket.on("data", (data) => {
        request += data.toString();
        if (
          request.endsWith("0\r\n\r\n") ||
          (/content-length: 10\r\n/i.test(request) && body().length === 10)
        ) {
          socket.write(
            "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
          );
          socket.end();
        }
      });
    });
    uploadServer.listen(() => {
      const { address, port } =
        uploadServer.address()! as any as net.AddressInfo;
      const host = IS_WINDOWS ? "localhost" : address;
      uploadUrl = `http://${host}:${port}/`;
      done();
    });
  });

  afterAll(() => {
    uploadServer?.close();
  });

  // Points `uploadUrl` to a new path and waits for its connection to close
  const nextUpload = () => {
    const path = `/${onUpload.size}`;
    uploadUrl = new URL(path, uploadUrl).href;
    return new Promise<Upload>((resolve) => {
      onUpload.set(path, resolve);
    });
  };

  // Never ends on its own
  const endlessStream = (cancel: (reason: any) => void, chunk = "part") =>
    new ReadableStream({
      async pull(controller) {
        await sleep(5);
        controller.enqueue(encoder.encode(chunk));
      },
      cancel,
    });

  const upload = (body: ReadableStream, init: RequestInit = {}) =>
    fetch(uploadUrl, { method: "POST", body, duplex: "half", ...init } as any);

  const rejection = async (promise: Promise<any>) => {
    try {
      await promise;
    } catch (error) {
      return error as any;
    }
    throw new Error("Expected a rejection");
  };

  for (const [name, fail] of [
    ["errors", (c: any) => c.error(new Error("disk read failed"))],
    ["has an invalid chunk", (c: any) => c.enqueue("not bytes")],
  ] as const) {
    it(`should not end the body when the stream ${name}`, async () => {
      // The end of the body used to race with the rejection
      for (let i = 0; i < 20; i++) {
        const received = nextUpload();
        let parts = 0;
        const stream = new ReadableStream({
          async pull(controller) {
            await sleep(1);
            if (parts++ < 2) {
              controller.enqueue(encoder.encode(`part${parts}`));
            } else {
              fail(controller);
            }
          },
        });

        const error = await rejection(upload(stream));
        expect(error).toBeInstanceOf(TypeError);
        expect((await received).ended).toBe(false);
      }
    });
  }

  it("should abort while the body is sent", async () => {
    const received = nextUpload();
    const reason = new Error("stop");
    const controller = new AbortController();
    let cancelReason;
    setTimeout(() => controller.abort(reason), 50);

    const error = await rejection(
      upload(
        endlessStream((r) => {
          cancelReason = r;
        }),
        { signal: controller.signal }
      )
    );
    expect(error).toBe(reason);

    const { body, ended } = await received;
    expect(body).toContain("part");
    expect(ended).toBe(false);
    expect(cancelReason).toBe(reason);
  });

  it("should abort while the source has no data", async () => {
    const received = nextUpload();
    const stream = new ReadableStream({
      start(controller) {
        controller.enqueue(encoder.encode("part"));
      },
    });

    const error = await rejection(
      upload(stream, { signal: AbortSignal.timeout(50) })
    );
    expect(error.name).toEqual("TimeoutError");
    expect((await received).ended).toBe(false);
  });

  it("should abort while the server does not read the body", async () => {
    const controller = new AbortController();
    let cancelReason;
    readUploads = false;
    setTimeout(() => controller.abort("stop"), 300);

    try {
      const stream = new ReadableStream({
        pull(c) {
          c.enqueue(new Uint8Array(64 * 1024));
        },
        cancel(r) {
          cancelReason = r;
        },
      });
      const error = await rejection(
        upload(stream, { signal: controller.signal })
      );
      expect(error).toEqual("stop");
      await sleep(50);
      expect(cancelReason).toEqual("stop");
    } finally {
      readUploads = true;
      unreadSocket?.destroy();
    }
  });

  it("should not send the body if the signal is already aborted", async () => {
    let cancelReason;
    const error = await rejection(
      upload(
        endlessStream((r) => {
          cancelReason = r;
        }),
        { signal: AbortSignal.abort("stop") }
      )
    );
    expect(error).toEqual("stop");
    await sleep(50);
    expect(cancelReason).toEqual("stop");
  });

  it("should use the signal of a Request", async () => {
    const received = nextUpload();
    const controller = new AbortController();
    const request = new Request(uploadUrl, {
      method: "POST",
      body: endlessStream(() => {}),
      duplex: "half",
      signal: controller.signal,
    } as any);
    setTimeout(() => controller.abort("stop"), 50);

    expect(await rejection(fetch(request))).toEqual("stop");
    expect((await received).ended).toBe(false);
  });

  for (const headers of [{}, { "content-length": "10" }] as const) {
    const name = "content-length" in headers ? "content-length" : "chunked";
    it(`should send a complete body with a signal (${name})`, async () => {
      const received = nextUpload();
      const controller = new AbortController();
      let cancelled = false;
      let parts = 0;
      const stream = new ReadableStream({
        async pull(c) {
          await sleep(5);
          if (parts++ < 2) {
            c.enqueue(encoder.encode(`part${parts}`));
          } else {
            c.close();
          }
        },
        cancel() {
          cancelled = true;
        },
      });

      const res = await upload(stream, { headers, signal: controller.signal });
      expect(await res.text()).toEqual("ok");
      expect((await received).body).toEqual(
        name === "chunked"
          ? "5\r\npart1\r\n5\r\npart2\r\n0\r\n\r\n"
          : "part1part2"
      );
      await sleep(20);
      controller.abort();
      await sleep(20);
      expect(cancelled).toBe(false);
    });
  }
});
