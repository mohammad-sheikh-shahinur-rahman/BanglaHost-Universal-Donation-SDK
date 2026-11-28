import test from "node:test";
import assert from "node:assert/strict";
import crypto from "node:crypto";
import {
  InMemoryWebhookStore,
  TRANSACTION_STATES,
  createServerCheckoutSession,
  handleSignedWebhook,
} from "../src/index.mjs";

test("rejects session creation when merchant is unapproved", () => {
  const out = createServerCheckoutSession(
    { amount_minor: 50000, currency: "BDT", frequency: "one_time" },
    { merchantApproved: false, gatewayEndpoint: "" }
  );
  assert.equal(out.status, 503);
});

test("enforces server-side amount bounds and integer minor units", () => {
  const cfg = {
    merchantApproved: true,
    gatewayEndpoint: "https://sandbox.sslcommerz.com/gwprocess/v4/api.php",
    allowedCurrencies: ["BDT"],
    minimumAmountMajor: 100,
    maximumAmountMajor: 5000,
    supportsMonthly: false,
  };

  assert.equal(createServerCheckoutSession({ amount_minor: -100, currency: "BDT" }, cfg).status, 400);
  assert.equal(createServerCheckoutSession({ amount_minor: 500.5, currency: "BDT" }, cfg).status, 400);
  assert.equal(createServerCheckoutSession({ amount_minor: 50000, currency: "USD" }, cfg).status, 400);

  const ok = createServerCheckoutSession({ amount_minor: 50000, currency: "BDT" }, cfg);
  assert.equal(ok.status, 201);
  assert.equal(ok.body.state, TRANSACTION_STATES.PENDING);
});

test("verifies HMAC-SHA256 signature and enforces idempotent webhook handling", () => {
  const secret = "whsec_test_serverless";
  const store = new InMemoryWebhookStore();
  const rawBody = JSON.stringify({
    event_id: "evt_srv_1",
    transaction_ref: "bh_tx_1",
    state: "COMPLETED",
    amount_minor: 50000,
    currency: "BDT",
    subscription_id: "sub_01",
  });
  const sig = "sha256=" + crypto.createHmac("sha256", secret).update(rawBody).digest("hex");

  const bad = handleSignedWebhook({
    secret,
    rawBody,
    signatureHeader: "sha256=deadbeef",
    store,
  });
  assert.equal(bad.status, 401);

  const first = handleSignedWebhook({ secret, rawBody, signatureHeader: sig, store });
  assert.equal(first.status, 200);
  assert.equal(first.body.duplicate, false);
  assert.equal(store.transactions.get("bh_tx_1").state, "COMPLETED");
  assert.equal(store.subscriptions.get("sub_01").status, "active");

  const dup = handleSignedWebhook({ secret, rawBody, signatureHeader: sig, store });
  assert.equal(dup.status, 200);
  assert.equal(dup.body.duplicate, true);
});
