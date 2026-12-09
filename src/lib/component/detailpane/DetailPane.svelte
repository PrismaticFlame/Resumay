<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { openUrl } from "@tauri-apps/plugin-opener";
    import StatusPill from "../StatusPill.svelte";
    import { WORKTYPE, STATUS } from "$lib/status";
    import type { AppEvent } from "$lib/types";
    let { app, ondelete, onedit } = $props();
    let confirming = $state(false);
    let showResume = $state(false);
    let showTex = $state(false);

    import ResumeDisplayModal from "../Resume/ResumeDisplayModal.svelte";

    let wm = $derived(WORKTYPE[app.work_mode as keyof typeof WORKTYPE] ?? { label: app.work_mode });

    let events = $state<AppEvent[]>([]);

    let timeline = $derived([
        { label: "Applied", date: app.apply_date },
        ...events.map(e => ({
            label: STATUS[e.status as keyof typeof STATUS]?.label ?? e.note,
            date: e.date,
        })),
    ].sort((a, b) => a.date.localeCompare(b.date)));

    const withScheme = (u: string) => /^https?:\/\//.test(u) ? u : `https://${u}`;
    const go = (u: string) => {
        console.log("opening", withScheme(u));
        openUrl(withScheme(u)).then(() => console.log("ok"), console.error);
    };

    $effect(() => {
        invoke<AppEvent[]>("list_events", { applicationId: app.id }).then(e => events = e);
    });
</script>

<div class="pane divided">
    <section>
        <div class="top">
            <StatusPill status={app.status} />
        </div>
        <h2>{app.company}</h2>
        <p class="role">{app.position}</p>
        <!-- <span class="chip mode" style:color={wm?.fg} style:background={wm?.bg}>{wm?.label}</span> -->
        <p class="meta">
            {#if app.location}<span class="chip">{app.location || "-"}</span>{/if}
            {#if app.work_mode}<span class="chip mode" style:color={wm?.fg} style:background={wm?.bg}>{wm?.label}</span>{/if}
            {#if app.salary_range}<span class="chip">{app.salary_range || "-"}</span>{/if}
        </p>
        {#if app.next_step}<p class="next">Next: {app.next_step}</p>{/if}
        <div class="links">
            <button disabled={!app.website} onclick={() => go(app.website)}>Posting &#8599;</button>
            <button disabled={!app.portal} onclick={() => go(app.portal)}>Portal &#8599;</button> 
            <button class="edit" onclick={() => onedit(app)}>Edit &#9998;</button>
        </div>
    </section>

    <section>
        <h3>Timeline</h3>
        <ol class="timeline">
            {#each timeline as step}
                <li class="done">
                    <i></i><span>{step.label}</span><time>{step.date}</time>
                </li>
            {/each}
        </ol>
    </section>

    <section>
        <div class="row">
            <h3>Resume</h3>
        </div>
        <div class="file">
            <b>PDF</b><span class="mono">{app.resume_label ?? "-"}</span>
            <button disabled={!app.resume} onclick={() => (showResume = true)}>Open</button>
        </div>
        <!-- <div class="file">
            <b>TeX</b><span class="mono">{app.tex ?? "-"}</span>
            <button onclick={() => (showTex = true)}>Open</button>
        </div> -->

        {#if showResume}
            <ResumeDisplayModal resumeId={app.resume} label={app.resume_label} onclose={() => (showResume = false)} />
        {/if}
        <!-- {#if showTex}
            <ResumeDisplayModal onclose={() => (showTex = false)} />
        {/if} -->
    </section>
    
    <section>
        <h3>Portal login</h3>
        <dl>
            <dt>Portal</dt><dd>{app.portal ?? "-"}</dd>
            <dt>Website</dt><dd class="mono">{app.website ?? "—"}</dd>
            <dt>Username</dt><dd class="mono">{app.username ?? "—"}</dd>
            <!-- <dt>Password</dt>
            <dd class="pw">
                <span class="mono">{revealed ? password : "••••••••••"}</span>
                <button onclick={() => revealed =! revealed}>{revealed ? "Hide" : "Show"}</button>
            </dd> -->
        </dl>
    </section>

    <section>
        <h3>Job Description</h3>
        <p class="job_descrip">{app.job_description ?? ""}</p>
    </section>

    <section>
        <h3>Notes</h3>
        <p class="notes">{app.notes ?? "—"}</p>
        <h3>Referral</h3><p>{app.refer ?? "—"}</p>
    </section>

    
</div>

<div class="danger">
    {#if confirming}
        <span>Delete this application?</span>
        <button class="del" onclick={ondelete}>Yes, delete</button>
        <button onclick={() => confirming = false}>Cancel</button>
    {:else}
        <button class="del-ghost" onclick={() => confirming = true}>Delete</button>
    {/if}
</div>

<style>
    /* layout */
    .pane { padding: 0px; }
    section { padding: 20px 24px; display: flex; flex-direction: column; gap: 10px; }
    section p { margin: 0; }
    
    /* headings */
    h2 { margin: 10px 0 2px; font-size: 22px; font-weight: 600; }
    .role { margin: 0 0 20px; }
    h3 { margin: 0; font-size: 12px; font-weight: 600; color: var(--muted);
         text-transform: uppercase; letter-spacing: .06em; }
    section > * + h3 { margin-top: 10px; }

    /* header section */
    .top, .row { display: flex; align-items: center; justify-content: space-between; }
    .meta { display: flex; flex-wrap: wrap; gap: 6px 14px; color: var(--muted); font-size: 13px; }
    .meta span { padding: 3px 10px; border-radius: 6px;
             background: var(--bg); border: 1px solid var(--line); }
    .chip { padding: 3px 10px; border-radius: 999px; font-size: 12px; font-weight: 500;
        background: var(--surface-2); border: 1px solid var(--line); color: var(--ink); }
    .chip.mode { border-color: transparent; }
    .next { color: #9A3412; font-size: 13px; font-weight: 600; }
    .mono { font-family: 'IBM Plex Mono', monospace; font-size: 13px; }

    /* timeline */
    .timeline { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 12px; }
    .timeline li { display: flex; align-items: center; gap: 12px; color: var(--muted); }
    .timeline li span { flex: 1; }
    .timeline i { width: 12px; height: 12px; border-radius: 50%; border: 2px solid #9CA3AF;
                box-sizing: border-box; flex: none; }
    .timeline li.done { color: var(--ink); }
    .timeline li.done i { border-color: var(--accent); background: var(--accent); }
    .timeline time { font-family: 'IBM Plex Mono', monospace; font-size: 12px; color: var(--muted); }

    /* resume files */
    .file { display: flex; align-items: center; gap: 12px; }
    .file b { width: 40px; height: 40px; display: grid; place-items: center; flex: none;
            border-radius: 8px; background: var(--bg); font: 600 11px 'IBM Plex Mono', monospace; }
    .file span { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

    /* portal */
    dl { display: grid; grid-template-columns: 96px 1fr; gap: 8px 12px; align-items: center; margin: 0; }
    dt { color: var(--muted); font-size: 13px; }
    dd { margin: 0; min-width: 0; overflow-wrap: anywhere; }

    /* long text */
    .job_descrip, .notes { 
        white-space: pre-wrap;
        overflow-wrap: anywhere;
        max-height: 300px;
        overflow-y: auto; 
        padding: 10px;
        border-radius: 10px;
        outline: none;}

    /* buttons */
    section button, .edit, .danger button { min-height: 36px; padding: 0 12px; border-radius: 8px;
    border: 1px solid var(--btn-border); background: var(--btn-bg); color: var(--ink); cursor: pointer; }
    .edit, .danger button { min-height: 44px; padding: 0 14px; }   
    .links { display: flex; gap: 8px; margin-top: 4px; }
    .links button:disabled { opacity: .45; cursor: default; }

    /* delete row */    
    .danger { display: flex; align-items: center; gap: 8px; margin-top: 28px;
          padding-top: 16px; padding-left: 16px; border-top: 1px solid var(--line); }
    .del { background: #B91C1C !important; border-color: #B91C1C !important; color: #fff; }
    .del-ghost { color: var(--danger) !important; }

</style>