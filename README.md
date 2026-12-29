# Taurus Browser

A search homepage for your existing browser. Choose Google, DuckDuckGo, Bing or Brave. Guests open the selected search site in the same tab. Signed-in users with a configured server get web results inside Taurus. Switching engines on a results page runs a fresh search. Links take you to the original sites. Firefox can open Taurus and is a browser with configurable search providers.

## 1. Publish the homepage

1. Extract the ZIP. Open docs/index.html for a quick guest preview.
2. Create a public [GitHub repository](https://github.com/new) named taurus-browser. Upload the extracted contents and commit to main. The top level should contain docs, src, Cargo.toml, Cargo.lock and render.yaml. Hidden .github and .gitignore files are optional for web uploads.
3. Under Settings → Pages, choose Deploy from a branch → main → /docs → Save. When published, visit https://YOURNAME.github.io/taurus-browser/ with your GitHub username. Use the URL shown by Pages if different.

## 2. Add Google sign-in

1. Open the [Firebase console](https://console.firebase.google.com/), create a dedicated project and register a Web app using the web icon. Copy the Web app configuration.
2. Under Authentication → Sign-in method, enable Google, choose a support email and save. Under Authentication → Settings → Authorized domains, add YOURNAME.github.io without scheme or path.
3. In GitHub edit docs/config.js. Fill in apiKey, authDomain, projectId and appId from the Firebase Web app and commit. Keep the original Firebase authDomain. Sign-in uses a Google popup. Guests can still search.
4. For a site intended only for you, restrict who may use your backend before sharing. Any verified account allowed by this Firebase project can use your search quota.

## 3. Deploy Rust

1. Review [SerpApi plans and usage limits](https://serpapi.com/pricing) and obtain a private key from the [dashboard](https://serpapi.com/manage-api-key). Guest mode needs no subscription or key.
2. In [Render](https://dashboard.render.com/) choose New → Blueprint, connect this repository and select render.yaml. Check the plan before deploying. For manual Web Service setup choose Rust, build with `cargo build --release --locked` and start with `./target/release/taurus`.
3. Supply these environment variables in Render.

| Name | Value |
| --- | --- |
| FRONTEND_ORIGIN | https://YOURNAME.github.io without a trailing slash or repository path |
| FIREBASE_API_KEY | Same web apiKey as docs/config.js |
| SERPAPI_KEY | Private SerpApi key. Keep it out of GitHub and all frontend files. |

4. Visit the deployed service URL with /health appended. Expect ok. This checks the process only.
5. Set api in docs/config.js to the actual HTTPS Render URL without /health or /search. Commit to main and wait for Pages to republish. Sign in, run one search, then try another engine. Each submitted query can consume a search credit.

## Troubleshooting

- If sign-in fails, check the exact Pages hostname on the authorized domains list, Google sign-in settings and popup permissions.
- If searches leave Taurus, check that you are signed in and api is set. If the server is waking up, visit /health and retry. For 401 check the Firebase project and web key. For 502 check SerpApi quota, key and provider availability.
- Rust validates the Firebase ID token through accounts:lookup. The app uses no search history database. The host, Firebase and SerpApi process requests. Review their policies before public use. The server caps signed-in searches at 20 per minute per running instance. This resets after restart and cannot enforce a monthly budget. Monitor usage and add per-user quotas before a wider rollout.

## Local development

Run `cargo test --locked`. To run the API, set the three environment variables in your shell with FRONTEND_ORIGIN=http://localhost:8000 and run `cargo run --locked`. In a second terminal run `python3 -m http.server 8000 --directory docs`. Use http://localhost:8080 for api in a local configuration and add localhost to Firebase authorized domains. Restore production settings before committing.
