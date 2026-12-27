import {
  AgentApp,
  AgentAppHeader,
  AgentAppSidebar,
  type AppSidebarProject,
  DropdownMenuItem,
} from "agentui/native";
import { mount, platform, View } from "nsh";

const projects: AppSidebarProject[] = [
  {
    id: "acme-web",
    path: "~/code/acme-web",
    name: "acme-web",
    conversations: [
      {
        id: "short-row",
        title: "Quick check",
        icon: "Robot01",
      },
      {
        id: "long-zh",
        title: "项目构建流水线自动回归测试与端到端性能基线核对任务记录",
        icon: "Robot01",
      },
      {
        id: "long-en",
        title: "Investigate distributed cache invalidation across regional worker queues",
        icon: "Robot01",
      },
      {
        id: "long-zh-run",
        title: "整页刷新滚动位置丢失与状态同步边界条件排查跟进记录",
        icon: "Robot01",
        status: "running",
      },
      {
        id: "long-en-run",
        title: "Streaming response backpressure recovery and reconnect checkpoint verification",
        icon: "Robot01",
        status: "running",
      },
      {
        id: "parent-row",
        title: "Acme Workspace",
        icon: "Robot01",
        children: [
          {
            id: "depth-1",
            title: "第一层子会话：构建脚本退出码校验与日志归档流程整理",
            icon: "Robot01",
            children: [
              {
                id: "depth-2",
                title: "第二层子会话：长标题截断与按钮间距回归检查项清单",
                icon: "Robot01",
                children: [
                  {
                    id: "depth-3",
                    title: "第三层缩进长标题：确认省略号与右侧转圈和更多按钮互不重叠",
                    icon: "Robot01",
                    status: "running",
                  },
                ],
              },
            ],
          },
        ],
      },
    ],
  },
];

mount(() => (
  <AgentApp
    idiom={platform.idiom}
    defaultSidebarWidth={320}
    minMainWidthBesideSidebar={432}
    minTouchMainWidth={368}
    sidebar={() => (
      <AgentAppSidebar
        layout="tree"
        defaultProjectsOpen
        shown={Number.POSITIVE_INFINITY}
        searchable
        addable
        newConversations
        projects={projects}
        conversationMenu={() => (
          <>
            <DropdownMenuItem onPress={() => {}}>Rename</DropdownMenuItem>
            <DropdownMenuItem onPress={() => {}}>Archive</DropdownMenuItem>
          </>
        )}
      />
    )}
  >
    <AgentAppHeader title="Acme Workspace" />
    <View class="flex-1 bg-background" />
  </AgentApp>
));
