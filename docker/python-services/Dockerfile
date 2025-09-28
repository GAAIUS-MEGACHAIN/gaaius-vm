# Dockerfile for Python Services
FROM python:3.11-slim
WORKDIR /app
COPY ../../python-services /app
RUN pip install --no-cache-dir -r requirements.txt
ENTRYPOINT ["/app/docker-entrypoint.sh"]
