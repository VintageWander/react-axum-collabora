import "@mantine/core/styles.css";
import "@mantine/notifications/styles.css";

import { MantineProvider, Container } from "@mantine/core";
import { Outlet } from "react-router";
import { Notifications } from "@mantine/notifications";
import { QueryClientProvider } from "@/global/providers/QueryClientProvider";

export default () => (
  <QueryClientProvider>
    <MantineProvider>
      <Notifications />
      <Container size="95%" pt="md">
        <Outlet />
      </Container>
    </MantineProvider>
  </QueryClientProvider>
);
