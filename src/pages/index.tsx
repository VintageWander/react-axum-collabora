import { useGetFiles } from "@/modules/files/routes/get";
import { useUploadFile } from "@/modules/files/routes/upload";
import { useProfile } from "@/modules/users/routes/profile";
import { useNavigate } from "@/router";
import {
  Button,
  Divider,
  FileButton,
  Group,
  Stack,
  Text,
  Title,
} from "@mantine/core";
import { IconPencil } from "@tabler/icons-react";

export default () => {
  const navigate = useNavigate();

  const { data: profile } = useProfile();
  const { data: files } = useGetFiles();

  const { mutateAsync: uploadFile } = useUploadFile();

  const handleFileChange = async (file: File | null) => {
    if (!file) return;
    await uploadFile(file);
  };

  if (!profile) return <div>Loading...</div>;

  return (
    <Stack>
      <Title>Profile</Title>
      <Text>Your name is {profile.name}</Text>

      <Divider w="100%" />
      <Title>Files</Title>
      <Group>
        <FileButton onChange={handleFileChange}>
          {(props) => (
            <Button {...props} color="green">
              Upload File
            </Button>
          )}
        </FileButton>
      </Group>
      <Stack>
        {files && files.length > 0 ? (
          files.map((file) => (
            <Group key={file.id}>
              <Button
                color="gray"
                variant="subtle"
                h="45px"
                w="500px"
                justify="flex-start"
                onClick={() => {
                  window.open(file.url, "_blank");
                }}
                style={{
                  borderRadius: "8px",
                }}
              >
                <Text lineClamp={1}>{file.name}</Text>
              </Button>
              {["doc", "docx", "ppt", "pptx", "xls", "xlsx"].includes(
                file.extension
              ) && (
                <Button
                  h="45px"
                  px="12px"
                  variant="light"
                  onClick={() =>
                    navigate("/editor/:fileId", {
                      params: { fileId: file.id },
                    })
                  }
                  style={{ borderRadius: "8px" }}
                >
                  <IconPencil />
                </Button>
              )}
            </Group>
          ))
        ) : (
          <Text>You have no files</Text>
        )}
      </Stack>
    </Stack>
  );
};
