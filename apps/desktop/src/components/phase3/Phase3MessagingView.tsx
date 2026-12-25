import { useCallback, useEffect, useState } from "react";
import { apiClient } from "../../engine/apiClient";
import { errorMessage, formatNumber } from "../domainViewUtils";
import {
  DataTable,
  ErrorBanner,
  Field,
  GhostButton,
  PageHeader,
  PrimaryButton,
  StatCard,
  TabButtons,
  inputStyle,
} from "./Phase3Shared";

const TABS = [
  { id: "email", label: "Antrean Email" },
  { id: "notifications", label: "Notifikasi" },
  { id: "webhooks", label: "Webhook" },
];

export function Phase3MessagingView({ isTier0 = false }: { isTier0?: boolean } = {}) {
  const [tab, setTab] = useState("email");
  const [showAdvanced, setShowAdvanced] = useState(false);
  const [queue, setQueue] = useState<Record<string, unknown>[]>([]);
  const [notifications, setNotifications] = useState<Record<string, unknown>[]>([]);
  const [webhooks, setWebhooks] = useState<Record<string, unknown>[]>([]);
  const [webhookName, setWebhookName] = useState("");
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [queueRes, notifRes, webhookRes] = await Promise.all([
        apiClient.phase3.listEmailQueue(),
        apiClient.phase3.listNotificationLogs(),
        apiClient.phase3.listWebhookLogs(),
      ]);
      setQueue(queueRes.items);
      setNotifications(notifRes.items);
      setWebhooks(webhookRes.items);
    } catch (err) {
      setError(errorMessage(err, "Gagal memuat data email/notifikasi/webhook"));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const run = async (label: string, fn: () => Promise<string>) => {
    setBusy(label);
    setError(null);
    setNotice(null);
    try {
      const message = await fn();
      setNotice(message);
      await load();
    } catch (err) {
      setError(errorMessage(err, `Aksi '${label}' gagal`));
    } finally {
      setBusy(null);
    }
  };

  const flush = () =>
    run("Flush Email", async () => {
      const result = await apiClient.phase3.flushEmailQueue();
      return `Flush selesai: ${result.sent} terkirim, ${result.failed} gagal.`;
    });

  const sendItem = (name: string) =>
    run("Kirim Email", async () => {
      await apiClient.phase3.sendEmailQueueItem(name);
      return `Email ${name} diproses untuk dikirim.`;
    });

  const processNotifications = () =>
    run("Proses Notifikasi", async () => {
      const result = await apiClient.phase3.processNotifications();
      return `Notifikasi diproses: ${result.logs_created} log, ${result.emails_queued} email diantrekan.`;
    });

  const testWebhook = () => {
    if (!webhookName.trim()) {
      setError("Nama webhook wajib diisi untuk pengujian.");
      return;
    }
    void run("Uji Webhook", async () => {
      const result = await apiClient.phase3.testWebhook(webhookName.trim());
      return `Webhook ${String(result.webhook ?? webhookName)}: ${String(result.status ?? "sent")}.`;
    });
  };

  return (
    <div className="space-y-4 overflow-y-auto h-full pr-1" data-countimo-view="messaging">
      <PageHeader
        title="Email, Notifikasi & Webhook"
        subtitle="Pantau antrean email SMTP, log notifikasi, dan pengiriman webhook HMAC."
        onReload={() => void load()}
        loading={loading}
      />
      <div className="flex flex-wrap items-center gap-2">
        <TabButtons
          tabs={
            showAdvanced && isTier0 ? TABS : TABS.filter((item) => item.id !== "webhooks")
          }
          active={tab}
          onSelect={setTab}
        />
        {isTier0 && (
          <label className="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border border-gray-200 dark:border-gray-700 text-[11.5px] text-gray-600 dark:text-gray-300 cursor-pointer">
            <input
              type="checkbox"
              checked={showAdvanced}
              onChange={(e) => {
                const checked = e.target.checked;
                setShowAdvanced(checked);
                if (!checked && tab === "webhooks") setTab("email");
              }}
            />
            Mode Lanjutan (Admin Server)
          </label>
        )}
      </div>
      <ErrorBanner message={error} />
      {notice && (
        <div className="countimo-card p-3 text-[12.5px]" style={{ color: "var(--accent-emerald)" }}>
          {notice}
        </div>
      )}
      <div className="grid grid-cols-2 lg:grid-cols-3 gap-3">
        <StatCard label="Antrean Email" value={formatNumber(queue.length)} />
        <StatCard label="Log Notifikasi" value={formatNumber(notifications.length)} />
        {showAdvanced && isTier0 && (
          <StatCard label="Log Webhook" value={formatNumber(webhooks.length)} />
        )}
      </div>

      {tab === "email" && (
        <section className="countimo-card p-4 space-y-2">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="font-semibold text-[13px]">Antrean Email Keluar</div>
            <PrimaryButton onClick={() => void flush()} disabled={busy !== null}>
              Flush Antrean
            </PrimaryButton>
          </div>
          <DataTable
            rows={queue}
            emptyText={loading ? "Memuat antrean..." : "Belum ada email di antrean."}
            columns={[
              { key: "name", label: "Nomor" },
              { key: "sender", label: "Pengirim" },
              { key: "status", label: "Status" },
              { key: "reference_doctype", label: "Referensi" },
              { key: "error", label: "Error" },
            ]}
            actions={(row) => {
              const name = String(row.name ?? "");
              const status = String(row.status ?? "");
              if (!name || status === "Sent") return null;
              return (
                <GhostButton onClick={() => void sendItem(name)} disabled={busy !== null}>
                  Kirim
                </GhostButton>
              );
            }}
          />
        </section>
      )}

      {tab === "notifications" && (
        <section className="countimo-card p-4 space-y-2">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="font-semibold text-[13px]">Log Notifikasi</div>
            <PrimaryButton onClick={() => void processNotifications()} disabled={busy !== null}>
              Proses Notifikasi
            </PrimaryButton>
          </div>
          <DataTable
            rows={notifications}
            emptyText="Belum ada log notifikasi."
            columns={[
              { key: "name", label: "Nomor" },
              { key: "type", label: "Tipe" },
              { key: "title", label: "Judul" },
              { key: "document_type", label: "Dokumen" },
              { key: "for_user", label: "Untuk Pengguna" },
              { key: "read", label: "Dibaca" },
            ]}
          />
        </section>
      )}

      {tab === "webhooks" && (
        <>
          <section className="countimo-card p-4 flex flex-wrap items-end gap-3">
            <Field label="Nama Webhook">
              <input
                value={webhookName}
                onChange={(e) => setWebhookName(e.target.value)}
                placeholder="Webhook-0001"
                style={inputStyle}
              />
            </Field>
            <PrimaryButton onClick={testWebhook} disabled={busy !== null}>
              Uji Webhook
            </PrimaryButton>
          </section>
          <section className="countimo-card p-4 space-y-2">
            <div className="font-semibold text-[13px]">Log Pengiriman Webhook</div>
            <DataTable
              rows={webhooks}
              emptyText="Belum ada log webhook."
              columns={[
                { key: "name", label: "Nomor" },
                { key: "webhook", label: "Webhook" },
                { key: "reference_doctype", label: "DocType" },
                { key: "reference_document", label: "Dokumen" },
                { key: "response", label: "Respons" },
                { key: "error", label: "Error" },
              ]}
            />
          </section>
        </>
      )}
    </div>
  );
}
