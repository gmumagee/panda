#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <arpa/inet.h>
#include <sys/socket.h>

#define PORT      7878
#define BACKLOG   10
#define BUF_SIZE  4096
#define IP  "192.168.1.181"
/* ── HTML page ────────────────────────────────────────────────────── */
static const char PAGE[] =
    "<!DOCTYPE html>\n"
    "<html lang=\"en\">\n"
    "<head>\n"
    "  <meta charset=\"UTF-8\">\n"
    "  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n"
    "  <title>C API Server</title>\n"
    "  <style>\n"
    "    body { font-family: sans-serif; max-width: 600px; margin: 80px auto; padding: 0 1rem; }\n"
    "    h1   { color: #2c5f8a; }\n"
    "    code { background: #f4f4f4; padding: 2px 6px; border-radius: 4px; }\n"
    "  </style>\n"
    "</head>\n"
    "<body>\n"
    "  <h1>⚙️ C HTTP Server</h1>\n"
    "  <p>Your request reached the server successfully.</p>\n"
    "  <p>Served by a pure <code>POSIX sockets</code> C server — no libraries beyond libc.</p>\n"
    "</body>\n"
    "</html>\n";

static const char JSON_HELLO[] = "{\"message\":\"hello from C!\"}";
static const char NOT_FOUND[]  = "404 Not Found";

/* ── Build and send an HTTP/1.1 response ─────────────────────────── */
static void send_response(int fd,
                          const char *status,
                          const char *content_type,
                          const char *body)
{
    char header[512];
    int  body_len = (int)strlen(body);

    int header_len = snprintf(header, sizeof(header),
        "HTTP/1.1 %s\r\n"
        "Content-Type: %s\r\n"
        "Content-Length: %d\r\n"
        "Connection: close\r\n"
        "\r\n",
        status, content_type, body_len);

    write(fd, header, header_len);
    write(fd, body,   body_len);
}

/* ── Handle one connection ────────────────────────────────────────── */
static void handle(int client_fd)
{
    char buf[BUF_SIZE] = {0};

    /* Read enough to see the request line */
    ssize_t n = read(client_fd, buf, sizeof(buf) - 1);
    if (n <= 0) {
        close(client_fd);
        return;
    }
    buf[n] = '\0';

    /* Isolate just the first line for logging */
    char request_line[256] = {0};
    sscanf(buf, "%255[^\r\n]", request_line);
    printf("→ %s\n", request_line);

    /* Route */
    if (strncmp(buf, "GET / ",          6) == 0 ||
        strncmp(buf, "GET /index",      10) == 0) {
        send_response(client_fd, "200 OK",
                      "text/html; charset=utf-8", PAGE);

    } else if (strncmp(buf, "GET /api/hello", 14) == 0) {
        send_response(client_fd, "200 OK",
                      "application/json", JSON_HELLO);

    } else {
        send_response(client_fd, "404 Not Found",
                      "text/plain", NOT_FOUND);
    }

    close(client_fd);
}

/* ── Main ─────────────────────────────────────────────────────────── */
int main(void)
{
    int server_fd;
    struct sockaddr_in addr;
    int opt = 1;

    /* Create TCP socket */
    server_fd = socket(AF_INET, SOCK_STREAM, 0);
    if (server_fd < 0) { perror("socket"); exit(1); }

    /* Allow immediate reuse of the port after restart */
    setsockopt(server_fd, SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt));

    /* Bind to 127.0.0.1:7878 */
    memset(&addr, 0, sizeof(addr));
    addr.sin_family      = AF_INET;
    addr.sin_port        = htons(PORT);
    addr.sin_addr.s_addr = inet_addr(IP);
    
    if (bind(server_fd, (struct sockaddr *)&addr, sizeof(addr)) < 0) {
        perror("bind"); exit(1);
    }

    if (listen(server_fd, BACKLOG) < 0) {
        perror("listen"); exit(1);
    }

    printf("Listening on http://%s:%d\n", IP, PORT);
    printf("Open http://127.0.0.1:%d in your browser\n", PORT);

    /* Accept loop */
    for (;;) {
        struct sockaddr_in client_addr;
        socklen_t client_len = sizeof(client_addr);

        int client_fd = accept(server_fd,
                               (struct sockaddr *)&client_addr,
                               &client_len);
        if (client_fd < 0) {
            perror("accept");
            continue;
        }

        handle(client_fd);
    }

    close(server_fd);
    return 0;
}

