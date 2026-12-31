export const onRequest = ({ request, env }) => env.HUB.get(env.HUB.idFromName("all"), { locationHint: "enam" }).fetch(request);
