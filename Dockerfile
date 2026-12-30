
FROM python:3.11-slim

WORKDIR /app

ENV PYTHONUNBUFFERED=1
ENV PORT=7860
ENV REMBG_HOME=/root/.rembg

RUN apt-get update && apt-get install -y --no-install-recommends \
    libgomp1 \
    && rm -rf /var/lib/apt/lists/*

COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

# Download BiRefNet during image build
RUN python -c "from rembg import new_session; new_session('birefnet-general')"

COPY server.py .
COPY index.html .
COPY remove.html .
COPY bg.css .
COPY remove.css .
COPY bg.js .
COPY remove.js .
COPY image/ ./image/

EXPOSE 7860

CMD ["sh", "-c", "uvicorn server:app --host 0.0.0.0 --port ${PORT}"]
