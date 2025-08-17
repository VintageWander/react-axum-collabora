import { useGetFileCollaboraUrl } from "@/modules/files/routes/get";
import { useNavigate, useParams } from "@/router";
import { Button, Group, Stack } from "@mantine/core";
import { IconArrowLeft } from "@tabler/icons-react";

export default () => {
  const navigate = useNavigate();

  const { fileId } = useParams("/editor/:fileId");
  const { data: collaboraUrl } = useGetFileCollaboraUrl(fileId);

  if (!collaboraUrl) return <div>Loading...</div>;

  return (
    <Stack h="100vh" w="100%">
      <Group>
        <Button
          leftSection={<IconArrowLeft />}
          h="45px"
          color="indigo"
          onClick={() => navigate("/")}
          style={{ borderRadius: "8px" }}
        >
          Go back
        </Button>
      </Group>
      <iframe
        src={collaboraUrl}
        width="100%"
        height="90%"
        allow="clipboard-read *; clipboard-write *; fullscreen *"
      />
    </Stack>
  );
};
