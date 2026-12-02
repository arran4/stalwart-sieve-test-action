require ["fileinto", "imap4flags"];
if header :contains "Subject" "Newsletter" { fileinto "News"; } else { keep; }
