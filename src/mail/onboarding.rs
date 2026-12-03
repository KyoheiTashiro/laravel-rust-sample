use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "{name}さん、ようこそ")]
pub struct Welcome {
    pub name: String,
    pub url: String,
}

#[derive(Mailable)]
#[mail(subject = "最初のメモを書いてみませんか")]
pub struct GettingStartedTips {
    pub name: String,
    pub url: String,
}
