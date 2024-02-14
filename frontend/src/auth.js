import { SvelteKitAuth } from "@auth/sveltekit"
import Discord from "@auth/core/providers/discord"
import { DISCORD_ID, DISCORD_SECRET } from "$env/static/private"

export const { handle, signIn, signOut } = SvelteKitAuth({
  providers: [Discord({ clientId: DISCORD_ID, clientSecret: DISCORD_SECRET })]
})
