use super::*;

pub(crate) struct Executor {
  client: Client,
}

impl Executor {
  async fn edit(
    client: &Client,
    uri: &lsp::Url,
    range: lsp::Range,
    new_text: String,
  ) {
    client
      .apply_edit(lsp::WorkspaceEdit {
        changes: Some(HashMap::from([(
          uri.clone(),
          vec![lsp::TextEdit { range, new_text }],
        )])),
        ..Default::default()
      })
      .await
      .ok();
  }

  pub(crate) async fn execute(&self, params: lsp::ExecuteCommandParams) {
    if let Err(error) = self.try_execute(params).await {
      self
        .client
        .show_message(lsp::MessageType::ERROR, error)
        .await;
    }
  }

  pub(crate) fn new(client: Client) -> Self {
    Self { client }
  }

  async fn relay(
    stdout: impl AsyncBufRead + Unpin,
    stderr: impl AsyncBufRead + Unpin,
    output: mpsc::UnboundedSender<String>,
  ) {
    let mut stdout = stdout.lines();
    let mut stderr = stderr.lines();

    let mut stdout_eof = false;
    let mut stderr_eof = false;

    let mut buffer = String::new();

    let mut interval = time::interval(Duration::from_millis(50));

    interval.set_missed_tick_behavior(MissedTickBehavior::Delay);

    while !stdout_eof || !stderr_eof {
      let event = select! {
        line = stdout.next_line(), if !stdout_eof => Some((line, &mut stdout_eof)),
        line = stderr.next_line(), if !stderr_eof => Some((line, &mut stderr_eof)),
        _ = interval.tick() => None,
      };

      let flush = match event {
        Some((Ok(Some(line)), _)) => {
          buffer.push_str(&line);
          buffer.push('\n');
          buffer.len() > 1024
        }
        Some((Ok(None), eof)) => {
          *eof = true;
          false
        }
        Some((Err(error), _)) => {
          buffer.push_str("Error reading output: ");
          buffer.push_str(&error.to_string());
          buffer.push('\n');
          false
        }
        None => true,
      };

      if flush && !buffer.is_empty() {
        output.send(mem::take(&mut buffer)).ok();
      }
    }

    if !buffer.is_empty() {
      output.send(buffer).ok();
    }
  }

  async fn run(
    client: Client,
    mut command: AsyncCommand,
    uri: lsp::Url,
    recipe_name: String,
  ) {
    let mut child = match command.spawn() {
      Ok(child) => child,
      Err(error) => {
        client
          .show_message(
            lsp::MessageType::ERROR,
            format!("Failed to run recipe '{recipe_name}': {error}"),
          )
          .await;

        return;
      }
    };

    let stdout =
      BufReader::new(child.stdout.take().expect("Failed to capture stdout"));

    let stderr =
      BufReader::new(child.stderr.take().expect("Failed to capture stderr"));

    let (output, mut chunks) = mpsc::unbounded_channel::<String>();

    let write = async {
      let mut line = 0;

      while let Some(text) = chunks.recv().await {
        let newlines = u32::try_from(text.matches('\n').count())
          .expect("line count exceeds u32::MAX");

        Self::edit(&client, &uri, lsp::Range::at(line, 0, line, 0), text).await;

        line += newlines;
      }
    };

    tokio::join!(Self::relay(stdout, stderr, output), write);

    match child.wait().await {
      Ok(status) if !status.success() => {
        client
          .show_message(
            lsp::MessageType::WARNING,
            format!(
              "Recipe '{recipe_name}' completed with non-zero exit code: {status}"
            ),
          )
          .await;
      }
      Ok(_) => {}
      Err(error) => {
        client
          .show_message(
            lsp::MessageType::ERROR,
            format!("Error waiting for recipe '{recipe_name}': {error}"),
          )
          .await;
      }
    }
  }

  async fn run_recipe(&self, recipe_name: &str, justfile: PathBuf) {
    let directory = justfile.parent().map_or_default(Path::to_path_buf);

    let document_uri = lsp::Url::parse(&format!(
      "just-recipe:/{}/{}",
      directory.display(),
      recipe_name
    ))
    .unwrap_or_else(|_| lsp::Url::parse("just-recipe:/output").unwrap());

    let mut command = AsyncCommand::new("just");

    command.arg("--justfile").arg(justfile).arg(recipe_name);

    command
      .current_dir(directory.clone())
      .kill_on_drop(true)
      .stdin(Stdio::null())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped());

    let client = self.client.clone();

    client
      .show_document(lsp::ShowDocumentParams {
        uri: document_uri.clone(),
        external: Some(false),
        take_focus: Some(true),
        selection: None,
      })
      .await
      .ok();

    Self::edit(
      &client,
      &document_uri,
      lsp::Range::at(0, 0, u32::MAX, 0),
      String::new(),
    )
    .await;

    tokio::spawn(Self::run(
      client,
      command,
      document_uri,
      recipe_name.to_string(),
    ));
  }

  async fn try_execute(&self, params: lsp::ExecuteCommandParams) -> Result {
    match Command::try_from(params.command.as_str())? {
      Command::RunRecipe => {
        let (recipe_name, uri, has_required_parameters) =
          serde_json::from_value::<(String, lsp::Url, bool)>(Value::Array(
            params.arguments,
          ))?;

        let justfile = uri
          .to_file_path()
          .map_err(|()| just_lsp::Error::InvalidDocumentUri(uri))?;

        if has_required_parameters {
          self
            .client
            .show_message(
              lsp::MessageType::WARNING,
              "Running a recipe with required arguments is not yet supported.",
            )
            .await;

          return Ok(());
        }

        self.run_recipe(&recipe_name, justfile).await;
      }
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    tokio::io::{AsyncWriteExt, duplex},
  };

  #[tokio::test]
  async fn relay_flushes_idle_output() {
    let (mut stdout_writer, stdout) = duplex(64);
    let (_stderr_writer, stderr) = duplex(64);

    stdout_writer.write_all(b"foo\n").await.unwrap();

    let (output, mut chunks) = mpsc::unbounded_channel();

    tokio::spawn(Executor::relay(
      BufReader::new(stdout),
      BufReader::new(stderr),
      output,
    ));

    assert_eq!(
      time::timeout(Duration::from_secs(1), chunks.recv())
        .await
        .unwrap(),
      Some("foo\n".into()),
    );
  }

  #[tokio::test]
  async fn relay_flushes_on_eof() {
    let (output, mut chunks) = mpsc::unbounded_channel();

    Executor::relay(
      BufReader::new(&b"foo\nbar"[..]),
      BufReader::new(&b""[..]),
      output,
    )
    .await;

    assert_eq!(chunks.recv().await, Some("foo\nbar\n".into()));
    assert_eq!(chunks.recv().await, None);
  }
}
