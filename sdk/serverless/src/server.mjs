import http from "node:http";
import {
  InMemoryWebhookStore,
  createServerCheckoutSession,
  handleSignedWebhook,
} from "./index.mjs";

const PORT = Number(process.env.PORT || 8787);
const WEBHOOK_SECRET = process.env.DONATION_WEBHOOK_SECRET || "";
const GATEWAY_CONFIG = {
  merchantApproved: process.env.BD_MERCHANT_APPROVED === "true",
  gatewayEndpoint: process.env.BD_GATEWAY_ENDPOINT || "",
  allowedCurrencies: ["BDT"],
  minimumAmountMajor: 100,
  maximumAmountMajor: 50000,
  supportsMonthly: process.env.BD_SUPPORTS_MONTHLY === "true",
};

const store = new InMemoryWebhookStore();

function sendJson(res, status, data) {
  res.writeHead(status, { "content-type": "application/json; charset=utf-8" });
  res.end(JSON.stringify(data));
}

const server = http.createServer(async (req, res) => {
  const chunks = [];
  for await (const chunk of req) {
    chunks.push(chunk);
  }
  const rawBody = Buffer.concat(chunks).toString("utf8");

  if (req.method === "GET" && req.url === "/health") {
    return sendJson(res, 200, { ok: true, mode: "optional-serverless" });
  }
  if (req.method === "POST" && req.url === "/v1/sessions") {
    try {
      const payload = JSON.parse(rawBody || "{}");
      const out = createServerCheckoutSession(payload, GATEWAY_CONFIG);
      return sendJson(res, out.status, out.body);
    } catch {
      return sendJson(res, 400, { error: "Invalid JSON body." });
    }
  }
  if (req.method === "POST" && req.url === "/v1/webhooks/provider") {
    const sig = req.headers["x-banglahost-signature"];
    const out = handleSignedWebhook({
      secret: WEBHOOK_SECRET,
      rawBody,
      signatureHeader: Array.isArray(sig) ? sig[0] : sig,
      store,
    });
    return sendJson(res, out.status, out.body);
  }
  return sendJson(res, 404, { error: "Not found." });
});

server.listen(PORT, "127.0.0.1", () => {
  console.log(`BanglaHost optional serverless worker listening on http://127.0.0.1:${PORT}`);
});
