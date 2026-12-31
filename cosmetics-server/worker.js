// Cloudflare Worker — K4ZOKU Multiplayer Cosmetics Sync API (Free Tier)
// Routes:
//   GET  /api/cosmetics/:uuid  -> returns player's equipped cosmetics + guild tag
//   PUT  /api/cosmetics/:uuid  -> updates player's cosmetics (TTL 7 days in KV)

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const cors = {
      "Access-Control-Allow-Origin": "*",
      "Access-Control-Allow-Methods": "GET, PUT, OPTIONS",
      "Access-Control-Allow-Headers": "Content-Type",
      "Content-Type": "application/json",
    };

    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: cors });
    }

    const match = url.pathname.match(/^\/api\/cosmetics\/([0-9a-fA-F-]{32,36})$/);
    if (!match) {
      return new Response(JSON.stringify({ ok: true, service: "K4ZOKU Cosmetics API" }), {
        headers: cors,
      });
    }

    const uuid = match[1].replace(/-/g, "").toLowerCase();

    if (request.method === "GET") {
      const data = await env.COSMETICS_KV.get(`cos:${uuid}`);
      if (!data) {
        return new Response(JSON.stringify({ found: false }), { status: 404, headers: cors });
      }
      return new Response(data, { status: 200, headers: cors });
    }

    if (request.method === "PUT") {
      // Nothing proves a caller owns the UUID, so only the server owner may write.
      // Without an ADMIN_KEY secret, every write is refused.
      const auth = request.headers.get("Authorization") || "";
      if (!env.ADMIN_KEY || auth !== `Bearer ${env.ADMIN_KEY}`) {
        return new Response(JSON.stringify({ error: "Forbidden" }), {
          status: 403,
          headers: cors,
        });
      }
      try {
        const body = await request.json();
        const payload = {
          uuid,
          guild_tag: String(body.guild_tag || "K4ZK").slice(0, 6),
          color: String(body.color || "#22c55e").slice(0, 10),
          equipped: body.equipped || {},
          updated_at: Date.now(),
        };
        await env.COSMETICS_KV.put(`cos:${uuid}`, JSON.stringify(payload), {
          expirationTtl: 60 * 60 * 24 * 7,
        });
        return new Response(JSON.stringify({ ok: true, ...payload }), { headers: cors });
      } catch {
        return new Response(JSON.stringify({ error: "Invalid JSON" }), {
          status: 400,
          headers: cors,
        });
      }
    }

    return new Response(JSON.stringify({ error: "Method Not Allowed" }), {
      status: 405,
      headers: cors,
    });
  },
};
