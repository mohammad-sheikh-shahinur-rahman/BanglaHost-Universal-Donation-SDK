import crypto from "node:crypto";

export const TRANSACTION_STATES = Object.freeze({
  NOT_STARTED: "NOT_STARTED",
  CHECKOUT_OPENED: "CHECKOUT_OPENED",
  PENDING: "PENDING",
  COMPLETED: "COMPLETED",
  FAILED: "FAILED",
  CANCELLED: "CANCELLED",
  REFUNDED: "REFUNDED",
  DISPUTED: "DISPUTED",
  UNKNOWN: "UNKNOWN",
});

/**
 * Verifies an HMAC-SHA256 webhook signature in constant time.
 */
export function verifyWebhookSignature(secret, rawBody, signatureHeader) {
  if (!secret || !signatureHeader || typeof rawBody !== "string") {
    return false;
  }
  const clean = signatureHeader.trim().replace(/^sha256=/i, "").toLowerCase();
  const expected = crypto
    .createHmac("sha256", secret)
    .update(rawBody, "utf8")
    .digest("hex")
    .toLowerCase();

  const a = Buffer.from(expected, "ascii");
  const b = Buffer.from(clean, "ascii");
  return a.length === b.length && crypto.timingSafeEqual(a, b);
}

/**
 * In-memory idempotency and transaction store (swap with D1/KV/PostgreSQL in production).
 */
export class InMemoryWebhookStore {
  constructor() {
    this.processedEvents = new Set();
    this.transactions = new Map();
    this.subscriptions = new Map();
  }

  hasProcessedEvent(eventId) {
    return this.processedEvents.has(eventId);
  }

  markEventProcessed(eventId) {
    if (this.processedEvents.has(eventId)) return false;
    this.processedEvents.add(eventId);
    return true;
  }

  upsertTransaction(txId, record) {
    this.transactions.set(txId, { ...record, updatedAt: new Date().toISOString() });
  }

  upsertSubscription(subId, record) {
    this.subscriptions.set(subId, { ...record, updatedAt: new Date().toISOString() });
  }
}

/**
 * Creates a server-validated checkout session payload.
 * Never trusts client-supplied arbitrary prices outside server policy bounds or unapproved providers.
 */
export function createServerCheckoutSession(input, config) {
  if (!config?.merchantApproved || !config?.gatewayEndpoint) {
    return {
      status: 503,
      body: { error: "Gateway is disabled or awaiting merchant approval." },
    };
  }

  const currency = String(input?.currency || "").toUpperCase();
  const allowedCurrencies = config.allowedCurrencies || ["BDT"];
  if (!allowedCurrencies.includes(currency)) {
    return {
      status: 400,
      body: { error: `Unsupported currency '${currency}'.` },
    };
  }

  const amountMinor = Number(input?.amount_minor);
  const minMinor = (config.minimumAmountMajor ?? 10) * 100;
  const maxMinor = (config.maximumAmountMajor ?? 50000) * 100;
  if (!Number.isSafeInteger(amountMinor) || amountMinor < minMinor || amountMinor > maxMinor) {
    return {
      status: 400,
      body: { error: `amount_minor must be an integer between ${minMinor} and ${maxMinor}.` },
    };
  }

  const frequency = input?.frequency === "monthly" ? "monthly" : "one_time";
  if (frequency === "monthly" && !config.supportsMonthly) {
    return {
      status: 400,
      body: { error: "Recurring monthly billing is not enabled for this gateway." },
    };
  }

  const txId = `bh_${crypto.randomUUID()}`;
  return {
    status: 201,
    body: {
      transaction_ref: txId,
      state: TRANSACTION_STATES.PENDING,
      currency,
      amount_minor: amountMinor,
      frequency,
      note: "Session created; final payment status requires signed provider webhook verification.",
    },
  };
}

/**
 * Processes a signed webhook event idempotently.
 */
export function handleSignedWebhook({ secret, rawBody, signatureHeader, store }) {
  if (!verifyWebhookSignature(secret, rawBody, signatureHeader)) {
    return { status: 401, body: { error: "Invalid webhook signature." } };
  }

  let event;
  try {
    event = JSON.parse(rawBody);
  } catch {
    return { status: 400, body: { error: "Malformed webhook JSON." } };
  }

  const eventId = typeof event?.event_id === "string" ? event.event_id.trim() : "";
  const txId = typeof event?.transaction_ref === "string" ? event.transaction_ref.trim() : "";
  const rawState = typeof event?.state === "string" ? event.state.trim().toUpperCase() : "UNKNOWN";

  if (!eventId || !txId) {
    return { status: 400, body: { error: "Webhook missing event_id or transaction_ref." } };
  }

  if (!store.markEventProcessed(eventId)) {
    return { status: 200, body: { duplicate: true, event_id: eventId } };
  }

  const mappedState = Object.values(TRANSACTION_STATES).includes(rawState)
    ? rawState
    : TRANSACTION_STATES.UNKNOWN;

  store.upsertTransaction(txId, {
    transaction_ref: txId,
    state: mappedState,
    event_id: eventId,
    amount_minor: Number.isSafeInteger(event.amount_minor) ? event.amount_minor : null,
    currency: typeof event.currency === "string" ? event.currency : null,
  });

  if (typeof event.subscription_id === "string" && event.subscription_id.trim()) {
    store.upsertSubscription(event.subscription_id.trim(), {
      subscription_id: event.subscription_id.trim(),
      status: mappedState === TRANSACTION_STATES.COMPLETED ? "active" : mappedState.toLowerCase(),
    });
  }

  return {
    status: 200,
    body: { duplicate: false, event_id: eventId, transaction_ref: txId, state: mappedState },
  };
}
