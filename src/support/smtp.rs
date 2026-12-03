use laravel::mail::{Address, Email, SentMessage, Transport};
use lettre::address::Envelope;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

// ponytail: plain SMTP without TLS or auth, enough for Mailpit; add lettre's TLS feature and credentials for a real server...
pub struct SmtpTransport {
    mailer: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpTransport {
    pub fn new(host: &str, port: u16) -> Self {
        Self {
            mailer: AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host)
                .port(port)
                .build(),
        }
    }
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let recipients = email
            .to()
            .iter()
            .chain(email.cc())
            .chain(email.bcc())
            .map(mailbox)
            .collect::<laravel::Result<Vec<_>>>()?;

        let envelope = Envelope::new(Some(mailbox(email.from())?), recipients)?;

        self.mailer.send_raw(&envelope, &email.to_mime().await?).await?;

        Ok(SentMessage::new(email.id()))
    }
}

fn mailbox(address: &Address) -> laravel::Result<lettre::Address> {
    Ok(address.email().parse()?)
}
