import { getStoredLocale, type Locale } from "./i18n";

function locale(): Locale {
  return getStoredLocale() ?? "en";
}

export function getDemoConversationContent() {
  switch (locale()) {
    case "zh-TW":
      return {
        title: "週一主管同步",
        userPrompt: "請幫我整理今天的優先事項。",
        assistantReply: "你今天有三項跟進、一個 blocker，還有一份晨間 briefing 要先看。",
        summary: "使用者要求每日優先事項摘要，系統回覆了精簡的主管視角總覽。",
        memory: "使用者偏好精簡摘要，並希望先看到 blocker。",
        reply: (message: string) =>
          `Althea demo assistant 已收到：「${message}」。我先整理優先事項、阻塞點與下一步，並同步更新 conversation summary。`,
        summaryAfter: (title: string, count: number, message: string) =>
          `對話「${title}」目前共有 ${count} 則訊息事件。最新請求是：${message}`,
      };
    case "zh-CN":
      return {
        title: "周一高管同步",
        userPrompt: "请帮我整理今天的优先事项。",
        assistantReply: "你今天有三项跟进、一个 blocker，还有一份晨间 briefing 需要先查看。",
        summary: "用户请求每日优先事项摘要，系统返回了精简的高管视角总览。",
        memory: "用户偏好简洁摘要，并希望先看到 blocker。",
        reply: (message: string) =>
          `Althea demo assistant 已收到：“${message}”。我会先整理优先事项、阻塞点与下一步，并同步更新 conversation summary。`,
        summaryAfter: (title: string, count: number, message: string) =>
          `对话“${title}”当前共有 ${count} 条消息事件。最新请求是：${message}`,
      };
    default:
      return {
        title: "Monday Executive Sync",
        userPrompt: "Please summarize my priorities for today.",
        assistantReply:
          "You have three follow-ups, one blocker, and one morning briefing to review.",
        summary:
          "The user asked for a daily priority summary and received a short executive overview.",
        memory:
          "User prefers concise executive summaries with blockers highlighted first.",
        reply: (message: string) =>
          `Althea demo assistant received: "${message}". I prioritized blockers, next actions, and summary updates for the current thread.`,
        summaryAfter: (title: string, count: number, message: string) =>
          `Conversation '${title}' now tracks ${count} message events. Latest request: ${message}`,
      };
  }
}

export function getDemoConnectorStrings(provider: "gmail" | "outlook") {
  switch (locale()) {
    case "zh-TW":
      if (provider === "gmail") {
        return {
          label: "高階主管 Gmail",
          tasks: ["檢查主管未讀郵件", "回覆財務團隊更新", "整理低優先電子報"],
          briefing:
            "高階主管 Gmail 的同步已完成，已整理出三項 inbox 行動，最高優先是檢查主管未讀信件。",
          notificationTitle: "GMAIL 同步完成",
          notificationBody: "gmail 已重新生成高階主管 Gmail 的 task 與 briefing snapshots。",
        };
      }
      return {
        label: "主管 Outlook",
        tasks: ["整理 Outlook 待跟進事項", "準備待核准項目的回覆", "標記下次站會要追的信件"],
        briefing: "主管 Outlook 的同步已完成，待跟進事項與審批相關郵件已整理完成。",
        notificationTitle: "OUTLOOK 同步完成",
        notificationBody: "outlook 已重新生成主管 Outlook 的 task 與 briefing snapshots。",
      };
    case "zh-CN":
      if (provider === "gmail") {
        return {
          label: "高管 Gmail",
          tasks: ["检查高管未读邮件", "回复财务团队更新", "整理低优先级订阅邮件"],
          briefing:
            "高管 Gmail 的同步已完成，已整理出三项 inbox 行动，最高优先是检查高管未读邮件。",
          notificationTitle: "GMAIL 同步完成",
          notificationBody: "gmail 已重新生成高管 Gmail 的 task 与 briefing snapshots。",
        };
      }
      return {
        label: "主管 Outlook",
        tasks: ["整理 Outlook 待跟进事项", "准备待审批项目的回复", "标记下次站会要跟进的邮件"],
        briefing: "主管 Outlook 的同步已完成，待跟进事项与审批相关邮件已整理完成。",
        notificationTitle: "OUTLOOK 同步完成",
        notificationBody: "outlook 已重新生成主管 Outlook 的 task 与 briefing snapshots。",
      };
    default:
      if (provider === "gmail") {
        return {
          label: "Executive Gmail",
          tasks: [
            "Review unread messages from Executive Gmail",
            "Reply to finance team update",
            "Archive low-signal newsletters",
          ],
          briefing:
            "Gmail sync completed for Executive Gmail. Three inbox actions were extracted and the highest priority item is reviewing unread executive messages.",
          notificationTitle: "GMAIL sync complete",
          notificationBody:
            "gmail generated fresh task and briefing snapshots for Executive Gmail.",
        };
      }
      return {
        label: "Leadership Outlook",
        tasks: [
          "Triage Outlook follow-ups",
          "Prepare responses for pending approvals",
          "Flag email for the next standup",
        ],
        briefing:
          "Outlook sync completed for Leadership Outlook. Follow-ups and approval-related mail were summarized for the next work block.",
        notificationTitle: "OUTLOOK sync complete",
        notificationBody:
          "outlook generated fresh task and briefing snapshots for Leadership Outlook.",
      };
  }
}
